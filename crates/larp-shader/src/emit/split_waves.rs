//! Console waves of 32 lanes on a host whose waves are 64 lanes and nothing else (AMD GCN:
//! Vega, Polaris; `WaveLaneCountMin == 64`).
//!
//! A compute program whose console waves are 32 lanes declares `WaveSize(32)` where the host
//! can run it (NVIDIA, AMD RDNA). GCN cannot: such a pipeline is refused. With
//! [`Shader::split_waves`] the program is lowered exactly as for a host of 32-lane waves, and
//! every wave operation it makes is emitted for one half of a host wave of 64: lanes 0-31 are
//! one console wave and lanes 32-63 the next. The thread relabelling of console lanes
//! (`Lower::thread_id`) then needs nothing else: its "first lane of the wave" is the half's,
//! its lane index the lane's place in the half.
//!
//! Every form below is built of host wave operations whose results the lane picks by its
//! half, so the optimiser's wave-uniformity analysis (`bitcode::opt`) never takes a value
//! of one half for the whole host wave.

use super::bitcode::{Attr, Bin, Cast, Ty, V, pred};
use super::shader::Shader;

/// DXIL wave operation opcodes ([`Shader::op`]) that [`Shader::split_waves`] rewrites.
pub(super) fn rewrites(opcode: u32) -> bool {
    matches!(opcode, 110..=121 | 135 | 136)
}

/// The `dx.op` overload suffix of a name (`"waveActiveOp.f32"`: `".f32"`; none: `""`).
fn suffix(name: &str) -> &str {
    name.find('.').map_or("", |i| &name[i..])
}

impl Shader {
    /// The host lane, and whether it is in the upper half (lanes 32-63), in `block`.
    fn host_lane(&mut self, block: usize) -> (V, V) {
        let i32t = self.t.i32;
        let lane = self.op_native(block, "waveGetLaneIndex", Attr::ReadOnly, i32t, 111, &[]);
        let k32 = self.m.i32(32);
        let bit = self.m.bin(block, Bin::And, lane, k32);
        let z = self.m.i32(0);
        let upper = self.m.cmp(block, pred::NE, bit, z);
        (lane, upper)
    }

    /// The bits of `c` of the lanes of this lane's half (a console wave), as an `i32`.
    fn half_ballot_word(&mut self, block: usize, c: V, upper: V) -> V {
        let i32t = self.t.i32;
        let four = self.m.named_struct("dx.types.fouri32", vec![i32t; 4]);
        let b = self.op_native(block, "waveActiveBallot", Attr::NoUnwind, four, 116, &[c]);
        let lo = self.m.extract(block, b, 0);
        let hi = self.m.extract(block, b, 1);
        self.m.select(block, upper, hi, lo)
    }

    /// The host lane of the first active lane of this lane's half.
    fn half_first_lane(&mut self, block: usize, lane: V, upper: V) -> V {
        let i32t = self.t.i32;
        let yes = self.m.bool(true);
        let word = self.half_ballot_word(block, yes, upper);
        // FirstbitLo (dx.op 32): the lowest set bit; the lane itself is active, so one is set.
        let first = self.op_native(block, "unaryBits.i32", Attr::ReadNone, i32t, 32, &[word]);
        let k32 = self.m.i32(32);
        let half = self.m.bin(block, Bin::And, lane, k32);
        self.m.bin(block, Bin::Or, first, half)
    }

    /// A constant of the scalar type `ty` with the bits `bits`.
    fn scalar_bits(&mut self, ty: Ty, bits: u64) -> Option<V> {
        let (width, float) = self.m.scalar_kind(ty)?;
        if !float {
            let v = if width >= 64 {
                bits as i64
            } else {
                ((bits << (64 - width)) as i64) >> (64 - width)
            };
            return Some(self.m.int_const(ty, v));
        }
        if width == 32 {
            return Some(self.m.f32(bits as u32));
        }
        // A double: an `i64` constant's bits (constants of the module are `f32` or integers).
        let i64t = self.m.int(64);
        let k = self.m.int_const(i64t, bits as i64);
        Some(self.m.cast(self.entry, Cast::Bitcast, k, ty))
    }

    /// The value that leaves `op` of `ty` unchanged: `kind` 0 sum, 1 product, 2 min, 3 max
    /// (`waveActiveOp`, `wavePrefixOp`; `unsigned`: the sign argument), or with `bit` the
    /// `waveActiveBit` operation (0 and, 1 or, 2 xor).
    fn identity(&mut self, ty: Ty, kind: u8, unsigned: bool, bit: bool) -> Option<V> {
        let (width, float) = self.m.scalar_kind(ty)?;
        let ones = if width >= 64 {
            u64::MAX
        } else {
            (1u64 << width) - 1
        };
        let sign = 1u64 << (width - 1);
        let bits = if bit {
            match kind {
                0 => ones,
                1 | 2 => 0,
                _ => return None,
            }
        } else if float {
            let (zero_neg, one, inf) = if width == 64 {
                (1u64 << 63, 0x3FF0_0000_0000_0000, 0x7FF0_0000_0000_0000)
            } else {
                (0x8000_0000, 0x3F80_0000, 0x7F80_0000)
            };
            match kind {
                0 => zero_neg,
                1 => one,
                2 => inf,
                3 => inf | sign,
                _ => return None,
            }
        } else {
            match (kind, unsigned) {
                (0, _) => 0,
                (1, _) => 1,
                (2, true) => ones,
                (2, false) => sign - 1,
                (3, true) => 0,
                (3, false) => sign,
                _ => return None,
            }
        };
        self.scalar_bits(ty, bits)
    }

    /// Wave operation `opcode` as one console wave of 32 lanes, half of a host wave of 64
    /// ([`Shader::split_waves`]), or `None` to emit it as the host runs it.
    pub(super) fn split_wave_op(
        &mut self,
        block: usize,
        name: &str,
        attr: Attr,
        ret: Ty,
        opcode: u32,
        args: &[V],
    ) -> Option<V> {
        let i32t = self.t.i32;
        let b = block;
        Some(match (opcode, args) {
            // WaveIsFirstLane
            (110, []) => {
                let (lane, upper) = self.host_lane(b);
                let first = self.half_first_lane(b, lane, upper);
                self.m.cmp(b, pred::EQ, lane, first)
            }
            // WaveGetLaneIndex: the lane's place in its console wave
            (111, []) => {
                let (lane, _) = self.host_lane(b);
                let k31 = self.m.i32(31);
                self.m.bin(b, Bin::And, lane, k31)
            }
            // WaveGetLaneCount
            (112, []) => self.m.i32(32),
            // WaveAnyTrue, WaveAllTrue
            (113 | 114, &[c]) => {
                let (_, upper) = self.host_lane(b);
                let c = if opcode == 114 {
                    let t = self.m.bool(true);
                    self.m.bin(b, Bin::Xor, c, t)
                } else {
                    c
                };
                let word = self.half_ballot_word(b, c, upper);
                let z = self.m.i32(0);
                self.m
                    .cmp(b, if opcode == 113 { pred::NE } else { pred::EQ }, word, z)
            }
            // WaveActiveAllEqual: every lane's value is the half's first lane's
            (115, &[x]) => {
                let read = format!("waveReadLaneFirst{}", suffix(name));
                let ty = self.m.type_of(x);
                let first = self.split_wave_op(b, &read, Attr::NoUnwind, ty, 118, &[x])?;
                let (_, float) = self.m.scalar_kind(self.m.type_of(x))?;
                let same = self
                    .m
                    .cmp(b, if float { pred::OEQ } else { pred::EQ }, x, first);
                let not = {
                    let t = self.m.bool(true);
                    self.m.bin(b, Bin::Xor, same, t)
                };
                let (_, upper) = self.host_lane(b);
                let word = self.half_ballot_word(b, not, upper);
                let z = self.m.i32(0);
                self.m.cmp(b, pred::EQ, word, z)
            }
            // WaveActiveBallot: the host's ballot, read by its half ([`Module::extract`])
            (116, &[_]) => {
                let (_, upper) = self.host_lane(b);
                let r = self.op_native(b, name, attr, ret, opcode, args);
                self.m.set_half_ballot(r, upper);
                r
            }
            // WaveReadLaneAt: the lane of the reader's half
            (117, &[x, at]) => {
                let (lane, _) = self.host_lane(b);
                let (k31, k32) = (self.m.i32(31), self.m.i32(32));
                let within = self.m.bin(b, Bin::And, at, k31);
                let half = self.m.bin(b, Bin::And, lane, k32);
                let at = self.m.bin(b, Bin::Or, within, half);
                self.op_native(b, name, attr, ret, opcode, &[x, at])
            }
            // WaveReadLaneFirst: the first active lane of the reader's half
            (118, &[x]) => {
                let (lane, upper) = self.host_lane(b);
                let at = self.half_first_lane(b, lane, upper);
                let read = format!("waveReadLaneAt{}", suffix(name));
                self.op_native(b, &read, Attr::NoUnwind, ret, 117, &[x, at])
            }
            // WaveActiveOp, WaveActiveBit: once for each half, every lane of the other half
            // giving the operation's identity
            (119 | 120, _) => {
                let &x = args.first()?;
                let kind = self.m.int_value(*args.get(1)?)? as u8;
                let unsigned = opcode == 119 && self.m.int_value(*args.get(2)?)? != 0;
                let ty = self.m.type_of(x);
                let id = self.identity(ty, kind, unsigned, opcode == 120)?;
                let (_, upper) = self.host_lane(b);
                let mine_lo = self.m.select(b, upper, id, x);
                let mine_hi = self.m.select(b, upper, x, id);
                let mut lo_args = args.to_vec();
                lo_args[0] = mine_lo;
                let lo = self.op_native(b, name, attr, ret, opcode, &lo_args);
                let mut hi_args = args.to_vec();
                hi_args[0] = mine_hi;
                let hi = self.op_native(b, name, attr, ret, opcode, &hi_args);
                self.m.select(b, upper, hi, lo)
            }
            // WavePrefixOp: a lane of the lower half sees only lower lanes below it; a lane of
            // the upper half sees the lower half as the identity
            (121, _) => {
                let &x = args.first()?;
                let kind = self.m.int_value(*args.get(1)?)? as u8;
                let unsigned = self.m.int_value(*args.get(2)?)? != 0;
                let ty = self.m.type_of(x);
                let id = self.identity(ty, kind, unsigned, false)?;
                let (_, upper) = self.host_lane(b);
                let lo = self.op_native(b, name, attr, ret, opcode, args);
                let mine_hi = self.m.select(b, upper, x, id);
                let mut hi_args = args.to_vec();
                hi_args[0] = mine_hi;
                let hi = self.op_native(b, name, attr, ret, opcode, &hi_args);
                self.m.select(b, upper, hi, lo)
            }
            // WaveAllBitCount, WavePrefixBitCount: bits of the half's ballot word
            (135 | 136, &[c]) => {
                let (lane, upper) = self.host_lane(b);
                let mut word = self.half_ballot_word(b, c, upper);
                if opcode == 136 {
                    let (k31, one) = (self.m.i32(31), self.m.i32(1));
                    let at = self.m.bin(b, Bin::And, lane, k31);
                    let bit = self.m.bin(b, Bin::Shl, one, at);
                    let below = self.m.bin(b, Bin::Sub, bit, one);
                    word = self.m.bin(b, Bin::And, word, below);
                }
                // Countbits (dx.op 31)
                self.op_native(b, "unaryBits.i32", Attr::ReadNone, i32t, 31, &[word])
            }
            _ => return None,
        })
    }
}
