//! [`crate::emit::split_waves`] run on a model of a host wave of 64 lanes: each wave operation
//! a console wave of 32 lanes makes, emitted for one half of the host wave, must give every
//! lane what its own console wave (its half) would give it.

use super::{Const, Module, Op, TypeDef, V};
use crate::emit::bitcode::{Attr, Bin, pred};
use crate::emit::shader::Shader;

/// A value in every lane of the host wave: a scalar's bits in `[0]`, a `fouri32`'s words.
type Lanes = Vec<[u64; 4]>;

fn width(m: &Module, v: V) -> (u32, bool) {
    let ty = m.type_of(v);
    match &m.types[ty.0 as usize] {
        TypeDef::Int(b) => (*b, false),
        TypeDef::Float => (32, true),
        TypeDef::Double => (64, true),
        _ => (128, false),
    }
}

fn mask(bits: u32, x: u64) -> u64 {
    if bits >= 64 {
        x
    } else {
        x & ((1u64 << bits) - 1)
    }
}

fn signed(bits: u32, x: u64) -> i64 {
    if bits >= 64 {
        x as i64
    } else {
        ((x << (64 - bits)) as i64) >> (64 - bits)
    }
}

/// Runs the entry block of `m` for the host lanes in `active`.
fn run(m: &Module, active: u64) -> Vec<Lanes> {
    let mut vals: Vec<Option<Lanes>> = vec![None; m.insts.len()];
    let get = |vals: &Vec<Option<Lanes>>, v: V| -> Lanes {
        match v {
            V::Inst(i) => vals[i as usize].clone().expect("defined before use"),
            V::Const(c) => {
                let (ty, k) = &m.consts[c as usize];
                let bits = match &m.types[ty.0 as usize] {
                    TypeDef::Int(b) => *b,
                    _ => 64,
                };
                let x = match k {
                    Const::Int(x) => mask(bits, *x as u64),
                    Const::Float(b) => u64::from(*b),
                    _ => 0,
                };
                vec![[x, 0, 0, 0]; 64]
            }
            _ => panic!("no value"),
        }
    };
    let here = |l: usize| active >> l & 1 != 0;
    for &id in &m.blocks[0].body {
        let inst = &m.insts[id as usize];
        let out_v = V::Inst(id);
        let (bits, float) = width(m, out_v);
        let r: Lanes = match &inst.op {
            Op::Bin(op, a, b) => {
                let (x, y) = (get(&vals, *a), get(&vals, *b));
                (0..64)
                    .map(|l| {
                        let (a, b) = (x[l][0], y[l][0]);
                        let r = if float && bits == 32 {
                            let (fa, fb) = (f32::from_bits(a as u32), f32::from_bits(b as u32));
                            u64::from(
                                match op {
                                    Bin::Add => fa + fb,
                                    Bin::Mul => fa * fb,
                                    Bin::Sub => fa - fb,
                                    _ => panic!("float {op:?}"),
                                }
                                .to_bits(),
                            )
                        } else {
                            match op {
                                Bin::Add => a.wrapping_add(b),
                                Bin::Sub => a.wrapping_sub(b),
                                Bin::Mul => a.wrapping_mul(b),
                                Bin::And => a & b,
                                Bin::Or => a | b,
                                Bin::Xor => a ^ b,
                                Bin::Shl => a << (b & 63),
                                Bin::LShr => a >> (b & 63),
                                _ => panic!("{op:?}"),
                            }
                        };
                        [mask(bits, r), 0, 0, 0]
                    })
                    .collect()
            }
            Op::Cmp(p, a, b) => {
                let (w, f) = width(m, *a);
                let (x, y) = (get(&vals, *a), get(&vals, *b));
                (0..64)
                    .map(|l| {
                        let (a, b) = (x[l][0], y[l][0]);
                        let t = if f {
                            let (fa, fb) = (f32::from_bits(a as u32), f32::from_bits(b as u32));
                            match *p {
                                pred::OEQ => fa == fb,
                                _ => panic!("float predicate {p}"),
                            }
                        } else {
                            let (sa, sb) = (signed(w, a), signed(w, b));
                            match *p {
                                pred::EQ => a == b,
                                pred::NE => a != b,
                                pred::IUGT => a > b,
                                pred::IUGE => a >= b,
                                pred::IULT => a < b,
                                pred::IULE => a <= b,
                                pred::SLT => sa < sb,
                                pred::SGT => sa > sb,
                                _ => panic!("predicate {p}"),
                            }
                        };
                        [u64::from(t), 0, 0, 0]
                    })
                    .collect()
            }
            Op::Select(c, t, f) => {
                let (c, t, f) = (get(&vals, *c), get(&vals, *t), get(&vals, *f));
                (0..64)
                    .map(|l| if c[l][0] != 0 { t[l] } else { f[l] })
                    .collect()
            }
            Op::Extract(a, i) => {
                let a = get(&vals, *a);
                (0..64).map(|l| [a[l][*i as usize], 0, 0, 0]).collect()
            }
            Op::Cast(_, v) => get(&vals, *v),
            Op::Call(f, args) => {
                let name = m.funcs[*f as usize].name.clone();
                let code = m.int_value(args[0]).expect("an opcode") as u32;
                let a: Vec<Lanes> = args[1..]
                    .iter()
                    .map(|&v| match v {
                        V::Inst(_) | V::Const(_) => get(&vals, v),
                        _ => vec![[0; 4]; 64],
                    })
                    .collect();
                let first = (0..64).find(|&l| here(l)).expect("a lane here");
                let ballot = |c: &Lanes| {
                    (0..64)
                        .filter(|&l| here(l) && c[l][0] != 0)
                        .fold(0u64, |m, l| m | 1 << l)
                };
                let (w, f) = args.get(1).map_or((32, false), |&v| width(m, v));
                let fold = |vals: &mut dyn Iterator<Item = u64>,
                            op: u64,
                            unsigned: bool,
                            bit: bool|
                 -> Option<u64> {
                    vals.reduce(|x, y| {
                        mask(
                            w,
                            if bit {
                                match op {
                                    0 => x & y,
                                    1 => x | y,
                                    _ => x ^ y,
                                }
                            } else if f {
                                let (fx, fy) = (f32::from_bits(x as u32), f32::from_bits(y as u32));
                                u64::from(
                                    match op {
                                        0 => fx + fy,
                                        1 => fx * fy,
                                        2 => fx.min(fy),
                                        _ => fx.max(fy),
                                    }
                                    .to_bits(),
                                )
                            } else {
                                match (op, unsigned) {
                                    (0, _) => x.wrapping_add(y),
                                    (1, _) => x.wrapping_mul(y),
                                    (2, true) => x.min(y),
                                    (3, true) => x.max(y),
                                    (2, false) => {
                                        if signed(w, x) <= signed(w, y) {
                                            x
                                        } else {
                                            y
                                        }
                                    }
                                    _ => {
                                        if signed(w, x) >= signed(w, y) {
                                            x
                                        } else {
                                            y
                                        }
                                    }
                                }
                            },
                        )
                    })
                };
                match code {
                    111 => (0..64).map(|l| [l as u64, 0, 0, 0]).collect(),
                    116 => {
                        let b = ballot(&a[0]);
                        vec![[b & 0xFFFF_FFFF, b >> 32, 0, 0]; 64]
                    }
                    117 => (0..64)
                        .map(|l| {
                            let at = a[1][l][0] as usize;
                            if here(l) {
                                assert!(
                                    at < 64 && here(at),
                                    "{name}: lane {l} reads lane {at}, not here"
                                );
                            }
                            [a[0][at.min(63)][0], 0, 0, 0]
                        })
                        .collect(),
                    118 => vec![[a[0][first][0], 0, 0, 0]; 64],
                    119 | 120 => {
                        let op = a[1][0][0];
                        let unsigned = code == 119 && a[2][0][0] != 0;
                        let r = fold(
                            &mut (0..64).filter(|&l| here(l)).map(|l| a[0][l][0]),
                            op,
                            unsigned,
                            code == 120,
                        )
                        .unwrap();
                        vec![[r, 0, 0, 0]; 64]
                    }
                    121 => {
                        let op = a[1][0][0];
                        let unsigned = a[2][0][0] != 0;
                        let id = if f {
                            if op == 0 { 0x8000_0000 } else { 0x3F80_0000 }
                        } else {
                            op
                        };
                        (0..64)
                            .map(|l| {
                                let below = (0..l).filter(|&k| here(k)).map(|k| a[0][k][0]);
                                [
                                    fold(
                                        &mut std::iter::once(id).chain(below),
                                        op,
                                        unsigned,
                                        false,
                                    )
                                    .unwrap(),
                                    0,
                                    0,
                                    0,
                                ]
                            })
                            .collect()
                    }
                    31 => (0..64)
                        .map(|l| [u64::from((a[0][l][0] as u32).count_ones()), 0, 0, 0])
                        .collect(),
                    32 => (0..64)
                        .map(|l| {
                            let x = a[0][l][0] as u32;
                            [
                                if x == 0 {
                                    0xFFFF_FFFF
                                } else {
                                    u64::from(x.trailing_zeros())
                                },
                                0,
                                0,
                                0,
                            ]
                        })
                        .collect(),
                    _ => panic!("{name} ({code}) has no model"),
                }
            }
            op => panic!("{op:?} has no model"),
        };
        vals[id as usize] = Some(r);
    }
    vals.into_iter().map(Option::unwrap_or_default).collect()
}

/// A shader whose wave operations are made for halves (`split_waves`), with per-lane values
/// made of the host lane: `x` an `i32`, `y` an `f32`, `c` an `i1`.
fn kit() -> (Shader, V, V, V) {
    let mut s = Shader::new(false);
    s.split_waves = true;
    let (b, i32t) = (s.entry, s.t.i32);
    let lane = s.op_native(b, "waveGetLaneIndex", Attr::ReadOnly, i32t, 111, &[]);
    let (k, j) = (s.m.i32(0x9E37_79B9), s.m.i32(0x5A5A_1234));
    let x = s.m.bin(b, Bin::Mul, lane, k);
    let x = s.m.bin(b, Bin::Xor, x, j);
    let (k7, k3) = (s.m.i32(7), s.m.i32(3));
    let t = s.m.bin(b, Bin::Mul, lane, k7);
    let t = s.m.bin(b, Bin::And, t, k3);
    let z = s.m.i32(0);
    let c = s.m.cmp(b, pred::NE, t, z);
    // y: lanes' small integers as floats, so that sums and products are exact
    let k15 = s.m.i32(15);
    let small = s.m.bin(b, Bin::And, x, k15);
    let k1 = s.m.i32(1);
    let small = s.m.bin(b, Bin::Add, small, k1);
    let f32t = s.t.f32;
    let y = s.m.cast(b, super::Cast::UiToFp, small, f32t);
    (s, x, y, c)
}

fn masks() -> Vec<u64> {
    let mut v = vec![
        u64::MAX,
        0xFFFF_FFFF,
        0xFFFF_FFFF_0000_0000,
        1,
        1 << 32,
        1 << 63 | 1,
        0x8000_0001_0000_0000,
    ];
    let mut seed = 0x2545_F491_4F6C_DD1Du64;
    for _ in 0..40 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        v.push(seed | 1 << (seed % 64));
    }
    v
}

/// The lanes of `l`'s half that are here, as host lanes.
fn half(active: u64, l: usize) -> impl Iterator<Item = usize> {
    let base = l & 32;
    (base..base + 32).filter(move |&k| active >> k & 1 != 0)
}

#[test]
fn every_wave_operation_is_its_half_wave_s() {
    for active in masks() {
        let (mut s, x, y, c) = kit();
        let (b, i32t, i1t, f32t) = (s.entry, s.t.i32, s.t.i1, s.t.f32);
        let four = s.m.named_struct("dx.types.fouri32", vec![i32t; 4]);
        let i8 = |s: &mut Shader, k: u8| s.m.i8(k);
        let lane = s.op(b, "waveGetLaneIndex", Attr::ReadOnly, i32t, 111, &[]);
        let count = s.op(b, "waveGetLaneCount", Attr::ReadNone, i32t, 112, &[]);
        let first_lane = s.op(b, "waveIsFirstLane", Attr::NoUnwind, i1t, 110, &[]);
        let any = s.op(b, "waveAnyTrue", Attr::NoUnwind, i1t, 113, &[c]);
        let all = s.op(b, "waveAllTrue", Attr::NoUnwind, i1t, 114, &[c]);
        let ballot = s.op(b, "waveActiveBallot", Attr::NoUnwind, four, 116, &[c]);
        let words: Vec<V> = (0..4).map(|k| s.m.extract(b, ballot, k)).collect();
        let first = s.op(b, "waveReadLaneFirst.i32", Attr::NoUnwind, i32t, 118, &[x]);
        let first_f = s.op(b, "waveReadLaneFirst.f32", Attr::NoUnwind, f32t, 118, &[y]);
        let all_eq = s.op(b, "waveActiveAllEqual.i32", Attr::NoUnwind, i1t, 115, &[x]);
        let all_eq_first = s.op(
            b,
            "waveActiveAllEqual.i32",
            Attr::NoUnwind,
            i1t,
            115,
            &[first],
        );
        let mut active_ops = Vec::new();
        for (op, unsigned) in [(0u8, 0u8), (1, 0), (2, 0), (3, 0), (2, 1), (3, 1)] {
            let (k, u) = (i8(&mut s, op), i8(&mut s, unsigned));
            active_ops.push((
                op,
                unsigned,
                false,
                s.op(b, "waveActiveOp.i32", Attr::NoUnwind, i32t, 119, &[x, k, u]),
            ));
            if unsigned == 0 {
                active_ops.push((
                    op,
                    0,
                    true,
                    s.op(b, "waveActiveOp.f32", Attr::NoUnwind, f32t, 119, &[y, k, u]),
                ));
            }
        }
        let mut bits = Vec::new();
        for op in 0..3u8 {
            let k = i8(&mut s, op);
            bits.push((
                op,
                s.op(b, "waveActiveBit.i32", Attr::NoUnwind, i32t, 120, &[x, k]),
            ));
        }
        let mut prefixes = Vec::new();
        for op in 0..2u8 {
            let (k, u) = (i8(&mut s, op), i8(&mut s, 0));
            prefixes.push((
                op,
                s.op(b, "wavePrefixOp.i32", Attr::NoUnwind, i32t, 121, &[x, k, u]),
            ));
        }
        let count_bits = s.op(b, "waveAllBitCount", Attr::NoUnwind, i32t, 135, &[c]);
        let prefix_bits = s.op(b, "wavePrefixBitCount", Attr::NoUnwind, i32t, 136, &[c]);
        // a lane read at a lane of the half: its first lane here, by console lane
        let k31 = s.m.i32(31);
        let at = s.op(
            b,
            "waveReadLaneFirst.i32",
            Attr::NoUnwind,
            i32t,
            118,
            &[lane],
        );
        let at = s.m.bin(b, Bin::And, at, k31);
        let read = s.op(b, "waveReadLaneAt.i32", Attr::NoUnwind, i32t, 117, &[x, at]);

        let vals = run(&s.m, active);
        let v = |k: V| -> Vec<u64> {
            match k {
                V::Inst(i) => vals[i as usize].iter().map(|w| w[0]).collect(),
                V::Const(_) => vec![mask(32, s.m.int_value(k).expect("an integer") as u64); 64],
                _ => panic!("no value"),
            }
        };
        let (xs, ys, cs) = (v(x), v(y), v(c));
        for l in (0..64).filter(|&l| active >> l & 1 != 0) {
            let h: Vec<usize> = half(active, l).collect();
            let at = format!("lanes {active:#018x}, lane {l}");
            let first_here = h[0];
            let word = h
                .iter()
                .filter(|&&k| cs[k] != 0)
                .fold(0u64, |m, &k| m | 1 << (k & 31));
            assert_eq!(v(lane)[l], (l & 31) as u64, "{at}: lane index");
            assert_eq!(v(count)[l], 32, "{at}");
            assert_eq!(
                v(first_lane)[l],
                u64::from(l == first_here),
                "{at}: first lane"
            );
            assert_eq!(v(any)[l], u64::from(word != 0), "{at}: any");
            assert_eq!(
                v(all)[l],
                u64::from(h.iter().all(|&k| cs[k] != 0)),
                "{at}: all"
            );
            assert_eq!(v(words[0])[l], word, "{at}: ballot");
            for &w in &words[1..] {
                assert_eq!(v(w)[l], 0, "{at}: ballot's upper words");
            }
            assert_eq!(v(first)[l], xs[first_here], "{at}: first");
            assert_eq!(v(first_f)[l], ys[first_here], "{at}: first f32");
            assert_eq!(
                v(all_eq)[l],
                u64::from(h.iter().all(|&k| xs[k] == xs[first_here])),
                "{at}: all equal"
            );
            assert_eq!(v(all_eq_first)[l], 1, "{at}: all equal of the first");
            for &(op, unsigned, float, r) in &active_ops {
                let vs = if float { &ys } else { &xs };
                let want = h.iter().map(|&k| vs[k]).reduce(|p, q| {
                    if float {
                        let (a, b) = (f32::from_bits(p as u32), f32::from_bits(q as u32));
                        u64::from(
                            match op {
                                0 => a + b,
                                1 => a * b,
                                2 => a.min(b),
                                _ => a.max(b),
                            }
                            .to_bits(),
                        )
                    } else {
                        let (a, b) = (p as u32, q as u32);
                        u64::from(match (op, unsigned) {
                            (0, _) => a.wrapping_add(b),
                            (1, _) => a.wrapping_mul(b),
                            (2, 1) => a.min(b),
                            (3, 1) => a.max(b),
                            (2, _) => (a as i32).min(b as i32) as u32,
                            _ => (a as i32).max(b as i32) as u32,
                        })
                    }
                });
                assert_eq!(
                    v(r)[l],
                    want.unwrap(),
                    "{at}: active op {op} unsigned {unsigned} float {float}"
                );
            }
            for &(op, r) in &bits {
                let want = h.iter().map(|&k| xs[k]).reduce(|p, q| match op {
                    0 => p & q,
                    1 => p | q,
                    _ => p ^ q,
                });
                assert_eq!(v(r)[l], want.unwrap(), "{at}: bit op {op}");
            }
            for &(op, r) in &prefixes {
                let want = h
                    .iter()
                    .take_while(|&&k| k < l)
                    .fold(u64::from(op == 1), |p, &k| {
                        u64::from(if op == 0 {
                            (p as u32).wrapping_add(xs[k] as u32)
                        } else {
                            (p as u32).wrapping_mul(xs[k] as u32)
                        })
                    });
                assert_eq!(v(r)[l], want, "{at}: prefix op {op}");
            }
            assert_eq!(
                v(count_bits)[l],
                u64::from(word.count_ones()),
                "{at}: bit count"
            );
            let below = word & ((1u64 << (l & 31)) - 1);
            assert_eq!(
                v(prefix_bits)[l],
                u64::from(below.count_ones()),
                "{at}: prefix bit count"
            );
            assert_eq!(v(read)[l], xs[first_here], "{at}: lane read");
        }
    }
}

/// Without `split_waves` the same operations are the host's own (one wave of 64).
#[test]
fn without_split_waves_the_operations_are_the_host_wave_s() {
    let (mut s, x, _, c) = kit();
    s.split_waves = false;
    let (b, i32t) = (s.entry, s.t.i32);
    let four = s.m.named_struct("dx.types.fouri32", vec![i32t; 4]);
    let ballot = s.op(b, "waveActiveBallot", Attr::NoUnwind, four, 116, &[c]);
    let hi = s.m.extract(b, ballot, 1);
    let first = s.op(b, "waveReadLaneFirst.i32", Attr::NoUnwind, i32t, 118, &[x]);
    let vals = run(&s.m, u64::MAX);
    let (V::Inst(h), V::Inst(f), V::Inst(xi), V::Inst(ci)) = (hi, first, x, c) else {
        panic!()
    };
    let want_hi = (32..64)
        .filter(|&l| vals[ci as usize][l][0] != 0)
        .fold(0u64, |m, l| m | 1 << (l - 32));
    assert_eq!(vals[h as usize][40][0], want_hi);
    assert_eq!(vals[f as usize][40][0], vals[xi as usize][0][0]);
}
