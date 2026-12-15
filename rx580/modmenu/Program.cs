// A menu over the game: switches groups of passes off or to every 2nd/4th frame while it runs (the file
// VICTORY_SKIP_FILE names) and changes a few detail values in the game's memory. Numpad 0 / 0 / F8 / Insert shows/hides it; numpad or arrows + Enter + Tab drive it.
// The SHADERS page reads the run's log (--log) and the shader cache (--cache) to show what is being built.
using System.Diagnostics;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.Drawing.Text;
using System.Globalization;
using System.Runtime.InteropServices;
using System.Text;
using System.Text.Json;
using System.Text.RegularExpressions;

namespace ModMenu;

static class W
{
    public delegate IntPtr Hook(int c, IntPtr w, IntPtr l);
    [DllImport("user32")] public static extern IntPtr SetWindowsHookEx(int id, Hook h, IntPtr m, uint t);
    [DllImport("user32")] public static extern IntPtr CallNextHookEx(IntPtr h, int c, IntPtr w, IntPtr l);
    [DllImport("kernel32", CharSet = CharSet.Unicode)] public static extern IntPtr GetModuleHandleW(string n);
    [DllImport("user32")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32")] public static extern short GetAsyncKeyState(int vk);
    [DllImport("user32")] public static extern bool GetWindowRect(IntPtr h, out R r);
    [DllImport("user32")] public static extern bool PrintWindow(IntPtr h, IntPtr dc, uint f);
    [DllImport("user32", CharSet = CharSet.Unicode)] public static extern int GetWindowTextW(IntPtr h, StringBuilder s, int n);
    [DllImport("kernel32")] public static extern IntPtr OpenProcess(uint a, bool b, int c);
    [DllImport("kernel32")] public static extern bool ReadProcessMemory(IntPtr h, IntPtr a, byte[] b, IntPtr n, out IntPtr r);
    [DllImport("kernel32")] public static extern bool WriteProcessMemory(IntPtr h, IntPtr a, byte[] b, IntPtr n, out IntPtr r);
    [DllImport("kernel32")] public static extern bool CloseHandle(IntPtr h);
    [DllImport("kernel32")] public static extern bool VirtualProtectEx(IntPtr h, IntPtr a, IntPtr n, uint p, out uint old);
    [DllImport("kernel32")] public static extern bool FlushInstructionCache(IntPtr h, IntPtr a, IntPtr n);
    [DllImport("kernel32")] public static extern IntPtr VirtualAllocEx(IntPtr h, IntPtr a, IntPtr n, uint type, uint prot);
    public struct R { public int L, T, Rt, B; }
}

class Item
{
    public string Page, Key, Name, Note, Live;
    public Func<string> DynamicName; // yerellestirilen dinamik ad (or. Dil / Kaydet / Yukle)
    public int Rate;            // gecis grubu: 0 acik, 2/4 = o kadar karede bir, 1 = kapali
    public bool Off { get => Rate == 1; set => Rate = value ? 1 : 0; }
    public float[] Steps;       // sayi ayari
    public int At = -1;         // secili basamak (-1: dokunulmadi)
    public long Rva;            // oyun bellegindeki adres (0: canli dosyadan)
    // Baslaticinin kalite yamasi bu degeri oyunun ayar fonksiyonunda sabit bir sayiyla yeniden yaziyor:
    // o sabitin adresi (Imm) ve yamali komutun bilinen baslangici (ImmAt'te ImmHead). Menu ikisini de yazar,
    // yoksa oyun her ayar turunda menunun degerini ezer (kucuk nesne eleme ~1 s sonra geri donuyordu).
    public long Imm, ImmAt;
    public string ImmHead;
    public bool GameStep;       // oyun adimi: deger ms, iki komutun okudugu sabit degisir
    public bool Smooth;         // akici hareket: kare suresi yumusatma kancasi (1 acik, 0 oyunun kendisi)
    public int[] Mul;           // DUNYA: LOD olcek blogunun (0xa15e100, 32 float) bu kayitlarini carpar
    // Kalite seviyesi (0 dusuk .. 3 ultra): oyunun kalite ayarlayicisinin yazdigi degerler (seviyeye gore tablo)
    // ve ayar fonksiyonunda baslaticinin "xor ecx, ecx" yamasi olan okumalar (menu "mov ecx, seviye" yazar).
    public (long Rva, float[] Vals, bool Byte)[] QTab;
    public long[] QSites;
    public bool DefOff;         // gecis grubu: yeni kurulumda kapali mi
    public string Def;          // sayi ayari: yeni kurulumdaki deger (aciklamanin altinda gosterilir)
    public Action Run;          // eylem
    public Func<string> Info;   // yalniz gosterilen deger (SHADERS sayfasi)
    public Func<int> Tone;      // 0 notr, 1 iyi, 2 uyari, 3 kotu
    public bool IsGroup => Steps == null && Run == null && Info == null;
}

class Saved
{
    public Dictionary<string, bool> Skip { get; set; } = new();
    public Dictionary<string, int> Val { get; set; } = new();
    public Dictionary<string, int> Rate { get; set; } = new();
    public bool? En { get; set; }
    public string Lang { get; set; }
    /// One-time changes already applied to this saved state (e.g. "probegather_off_028").
    public List<string> Done { get; set; } = new();
}

/// Follows the run's log as it grows: shaders translated, pipelines made/loaded and the ones still being made.
sealed class LogTail
{
    static readonly Regex Ansi = new(@"\x1b\[[0-9;]*m", RegexOptions.Compiled);
    static readonly Regex Fps = new(@"(\d+) draws/frame, dropped (\d+) without a host pipeline \((\d+) being made\)", RegexOptions.Compiled);
    static readonly Regex Known = new(@"known from earlier runs pipelines=(\d+) shaders=(\d+)", RegexOptions.Compiled);
    static readonly Regex MadeLoaded = new(@" made=(\d+) loaded=(\d+)", RegexOptions.Compiled);
    static readonly Regex FgMult = new(@"multiplier=(\d+)", RegexOptions.Compiled);

    public string Path;
    long pos;
    string carry = "";
    public int Translated, Created, BeingMade, Dropped, Draws, KnownPipes, KnownShaders, Made, Loaded;
    /// The multiplier frame gen started with ("... Frame Generation active ... multiplier=N"); 0 = not seen.
    public int FgStarted;
    public bool FpsSeen;

    public void Poll()
    {
        if (Path == null || !File.Exists(Path)) return;
        using var fs = new FileStream(Path, FileMode.Open, FileAccess.Read, FileShare.ReadWrite | FileShare.Delete);
        if (fs.Length < pos) { pos = 0; carry = ""; Translated = Created = BeingMade = Dropped = Draws = Made = Loaded = FgStarted = 0; FpsSeen = false; }
        long left = Math.Min(fs.Length - pos, 64L << 20);
        if (left <= 0) return;
        fs.Seek(pos, SeekOrigin.Begin);
        var buf = new byte[left];
        int got = 0, n;
        while (got < buf.Length && (n = fs.Read(buf, got, buf.Length - got)) > 0) got += n;
        pos += got;
        string text = carry + Encoding.UTF8.GetString(buf, 0, got);
        int last = text.LastIndexOf('\n');
        if (last < 0) { carry = text; return; }
        carry = text[(last + 1)..];
        foreach (var line in text[..last].Split('\n')) Line(line);
    }

    // TIMING page (12-07): where a frame's milliseconds go, from the engine's per-frame log lines.
    static readonly Regex TFrame = new(@"([0-9.]+) fps, ([0-9.]+) ms/frame \(([0-9.]+) preparing: copies ([0-9.]+) ms ([0-9.]+) MB, textures ([0-9.]+) ms [0-9.]+ MB; [0-9.]+ on the GPU; ([0-9.]+) copying back.*?heap buffers [0-9.]+ passes ([0-9.]+) ms", RegexOptions.Compiled);
    static readonly Regex TThin = new(@"\(VICTORY_THIN\): ([0-9.]+) in ([0-9.]+) ms", RegexOptions.Compiled);
    static readonly Regex TSubmit = new(@"that thread worked ([0-9.]+) ms; threads of the title waited [0-9.]+ ms for room in the line, ([0-9.]+) ms at presents", RegexOptions.Compiled);
    static readonly Regex TSync = new(@"([0-9.]+) whose record was new and was mirrored.*?first, ([0-9.]+) ms \(([0-9.]+) ms waited for\).*?([0-9.]+) making", RegexOptions.Compiled);
    static readonly Regex TCard = new(@"nothing of ours queued ([0-9.]+) ms \(the card about ([0-9.]+)% busy", RegexOptions.Compiled);
    static readonly Regex TTex = new(@"texture refreshes per frame, all threads: ([0-9.]+) ms", RegexOptions.Compiled);
    static readonly Regex TRelay = new(@"and was ([0-9.]+) ms landing in all", RegexOptions.Compiled);
    static readonly Regex TGuard = new(@"faults opened under the shared lock ([0-9.]+) \(([0-9.]+) ms waiting", RegexOptions.Compiled);
    static readonly Regex TShadow = new(@"shader writes looked for on the CPU per frame: .*?, ([0-9.]+) MB in (\d+) ranges of title buffers", RegexOptions.Compiled);
    static readonly Regex TPresent = new(@"times between presents over \d+ frames: shortest ([0-9.]+) ms, median ([0-9.]+), 95th percentile ([0-9.]+), 99th ([0-9.]+), longest ([0-9.]+)", RegexOptions.Compiled);
    public double TFps, TMs, TPrep, TCopies, TCopiesMb, TTextures, TCopyBack, THeapBuf;
    public double TThinCalls, TThinMs, TSubmitMs, TTitleWait, TSyncNew, TSyncMs, TSyncWait, TSyncMaking;
    public double TCardIdle, TCardBusy, TTexMs, TRelayMs, TGuardFaults, TGuardMs, TShadowMb, TShadowRanges;
    public double TPresMed, TPres95, TPresMax;
    public DateTime TSeen;

    static double D(Group g) => double.Parse(g.Value, CultureInfo.InvariantCulture);

    void Timing(string s)
    {
        Match m;
        if (s.Contains("ms/frame") && (m = TFrame.Match(s)).Success)
        {
            TFps = D(m.Groups[1]); TMs = D(m.Groups[2]); TPrep = D(m.Groups[3]); TCopies = D(m.Groups[4]); TCopiesMb = D(m.Groups[5]);
            TTextures = D(m.Groups[6]); TCopyBack = D(m.Groups[7]); THeapBuf = D(m.Groups[8]); TSeen = DateTime.Now;
        }
        else if (s.Contains("VICTORY_THIN") && (m = TThin.Match(s)).Success) { TThinCalls = D(m.Groups[1]); TThinMs = D(m.Groups[2]); }
        else if (s.Contains("VICTORY_ASYNC_SUBMIT") && (m = TSubmit.Match(s)).Success) { TSubmitMs = D(m.Groups[1]); TTitleWait = D(m.Groups[2]); }
        else if (s.Contains("copied into its heap as bytes") && (m = TSync.Match(s)).Success) { TSyncNew = D(m.Groups[1]); TSyncMs = D(m.Groups[2]); TSyncWait = D(m.Groups[3]); TSyncMaking = D(m.Groups[4]); }
        else if (s.Contains("the card's clock") && (m = TCard.Match(s)).Success) { TCardIdle = D(m.Groups[1]); TCardBusy = D(m.Groups[2]); }
        else if (s.Contains("texture refreshes per frame, all threads") && (m = TTex.Match(s)).Success) TTexMs = D(m.Groups[1]);
        else if (s.Contains("the relay per frame") && (m = TRelay.Match(s)).Success) TRelayMs = D(m.Groups[1]);
        else if (s.Contains("VICTORY_PORT_GUARD") && (m = TGuard.Match(s)).Success) { TGuardFaults = D(m.Groups[1]); TGuardMs = D(m.Groups[2]); }
        else if (s.Contains("shader writes looked for on the CPU") && (m = TShadow.Match(s)).Success) { TShadowMb = D(m.Groups[1]); TShadowRanges = D(m.Groups[2]); }
        else if (s.Contains("times between presents") && (m = TPresent.Match(s)).Success) { TPresMed = D(m.Groups[2]); TPres95 = D(m.Groups[3]); TPresMax = D(m.Groups[5]); }
    }

    void Line(string s)
    {
        if (s.IndexOf('\x1b') >= 0) s = Ansi.Replace(s, "");
        Timing(s);
        if (s.Contains("shader translated")) { Translated++; return; }
        if (s.Contains("host pipeline shaders=")) { Created++; return; }
        if (s.Contains("ms/frame"))
        {
            var m = Fps.Match(s);
            if (m.Success)
            {
                Draws = int.Parse(m.Groups[1].Value);
                Dropped = int.Parse(m.Groups[2].Value);
                BeingMade = int.Parse(m.Groups[3].Value);
                FpsSeen = true;
            }
            return;
        }
        if (s.Contains("Frame Generation active"))
        {
            var m = FgMult.Match(s);
            FgStarted = m.Success ? int.Parse(m.Groups[1].Value) : 2;
            return;
        }
        if (s.Contains("known from earlier runs"))
        {
            var m = Known.Match(s);
            if (m.Success) { KnownPipes = int.Parse(m.Groups[1].Value); KnownShaders = int.Parse(m.Groups[2].Value); }
            return;
        }
        if (s.Contains(" made=") && s.Contains("loaded="))
        {
            var m = MadeLoaded.Match(s);
            if (m.Success) { Made = Math.Max(Made, int.Parse(m.Groups[1].Value)); Loaded = Math.Max(Loaded, int.Parse(m.Groups[2].Value)); }
        }
    }
}

class Menu : Form
{
    // modmenu.exe [--groups <folder with skip_*.txt>] [--skip <skip file>] [--process <name>] [--log <run.log>] [--cache <cache dir>]
    // without them: this folder's ..\\skip, %LOCALAPPDATA%\victory-rx580\skip.txt, process "victory", the newest run log,
    // %LOCALAPPDATA%\OldWolf\cache-simo. --preview <png> [--page <n>] [--lang <en|tr|pt|fr|ar>|--tr] draws the menu with sample data and exits.
    static string Arg(string name, string otherwise)
    {
        var a = Environment.GetCommandLineArgs();
        int k = Array.IndexOf(a, "--" + name);
        return k > 0 && k + 1 < a.Length ? a[k + 1] : otherwise;
    }
    static readonly string Local = Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData);
    static readonly string State = Path.Combine(Local, "victory-rx580");
    // Without --groups (started by hand, not by the launcher): the package's <root>\rx580\skip (menu in
    // <root>\modmenu), else the dev tree's (rx580\modmenu\bin\Release\net8.0-windows -> rx580\skip).
    // 12-04: a player's menu looked in C:\Games\skip and said "missing: skip_killfx.txt".
    static readonly string Boot = Arg("groups", new[] { Path.Combine("..", "rx580"), "..", Path.Combine("..", "..", "..", "..") }
        .Select(up => Path.GetFullPath(Path.Combine(AppContext.BaseDirectory, up, "skip")))
        .FirstOrDefault(d => File.Exists(Path.Combine(d, "skip_killfx.txt")))
        ?? Path.GetFullPath(Path.Combine(AppContext.BaseDirectory, "..", "rx580", "skip")));
    static readonly string SkipFile = Arg("skip", Path.Combine(State, "skip.txt"));
    static readonly string PipePrepFile = Path.Combine(Path.GetDirectoryName(SkipFile) ?? State, "pipeprep.txt");
    static readonly string GameProcess = Arg("process", "victory");
    static readonly string LogArg = Arg("log", null);
    static readonly string CacheDir = Arg("cache", Path.Combine(Local, "OldWolf", "cache-simo"));
    static readonly string Auto = Path.Combine(State, "modmenu.json");
    static readonly CultureInfo Inv = CultureInfo.InvariantCulture;
    const string ShaderPage = "SHADERS";

    // renkler
    static readonly Color Bg1 = Color.FromArgb(22, 24, 31), Bg2 = Color.FromArgb(12, 13, 17), Line = Color.FromArgb(40, 255, 255, 255);
    static readonly Color Accent = Color.FromArgb(255, 150, 66), TextC = Color.FromArgb(234, 237, 243), Dim = Color.FromArgb(132, 140, 154);
    static readonly Color SelBg = Color.FromArgb(36, 41, 53), Card = Color.FromArgb(27, 30, 39);
    static readonly Color Good = Color.FromArgb(108, 226, 148), Warn = Color.FromArgb(255, 196, 86), Bad = Color.FromArgb(255, 110, 110), Neutral = Color.FromArgb(210, 214, 224);

    readonly List<Item> all = new();
    readonly string[] pages;
    readonly W.Hook hook, mouseHook;
    readonly System.Windows.Forms.Timer timer = new() { Interval = 250 };
    readonly Queue<(DateTime t, float ms)> hist = new();
    readonly LogTail tail = new();
    readonly bool preview;
    int page, row, pid, ticks;
    bool open = true, codeOk, counting;
    const string ProbeGatherOff = "probegather_off_028";
    const string ProbeGatherOn = "probegather_on_029";
    const string ScreenProbesOn = "spfilter_spinject_on_030";
    const string OcclusionMapOn = "hzb_on_031";
    const string FgFollowLauncher = "fg_follow_launcher_031";
    const string ScreenProbeRaysOn = "sptrace_sprays_on_032";
    const string RiskyOff = "risky_off_032";
    const string PipeWait50 = "pipewait_50_smooth1";
    const string BvhSkinRemoved = "bvhskin_removed_033";
    const int DefaultGameStepMs = 125;
    readonly HashSet<string> done = new();
    bool migrated;
    long prepFinishToken, prepMade, prepTotal, prepPending, prepEtaS = -1, prepDxCacheMb;
    string prepState = "";
    bool prepSeen, prepBg = true, prepCapped;
    string lang = "en";
    bool Rtl => Loc.IsRtl(lang);
    long modBase, modSize, cacheFiles = -1, cacheBytes;
    float ms;
    IntPtr game;
    string run, info = "";
    DateTime infoTill;

    protected override bool ShowWithoutActivation => true;
    protected override CreateParams CreateParams
    {
        get
        {
            var p = base.CreateParams;
            p.ExStyle |= 0x08000000 | 0x80 | 0x8 | 0x80000 | 0x20; // odak almaz, ustte, tiklama gecirir (fare kancadan gelir)
            return p;
        }
    }

    // Son cizimdeki sekme ve satir kutulari (fare icin).
    readonly List<(RectangleF r, int n)> tabHits = new(), rowHits = new();

    void G(string pg, string key, string name, string note, bool off = false) => all.Add(new Item { Page = pg, Key = key, Name = name, Note = note, Off = off, DefOff = off });
    /// The value a fresh install starts with (launcher, game or engine default), shown under the note.
    void Def(string v) => all[^1].Def = v;
    void V(string pg, string key, string name, string note, long rva, params float[] s) => all.Add(new Item { Page = pg, Key = key, Name = name, Note = note, Rva = rva, Steps = s });
    void L(string pg, string key, string name, string note, params float[] s) => all.Add(new Item { Page = pg, Key = key, Name = name, Note = note, Live = key, Steps = s });
    void Patched(long imm, long at, string head) { var x = all[^1]; x.Imm = imm; x.ImmAt = at; x.ImmHead = head; }
    void Q(string pg, string key, string name, string note, long[] sites, params (long, float[], bool)[] tab) =>
        all.Add(new Item { Page = pg, Key = key, Name = name, Note = note, QSites = sites, QTab = tab, Steps = new[] { 0f, 1f, 2f, 3f } });
    void A(string pg, string name, string note, Action a) => all.Add(new Item { Page = pg, Key = "act:" + name, Name = name, Note = note, Run = a });
    void ADyn(string pg, string key, Func<string> name, string note, Action a) => all.Add(new Item { Page = pg, Key = "act:" + key, DynamicName = name, Note = note, Run = a });
    void I(string pg, string name, string note, Func<string> val, Func<int> tone = null) => all.Add(new Item { Page = pg, Key = "info:" + name, Name = name, Note = note, Info = val, Tone = tone ?? (() => 0) });

    public Menu(bool preview = false)
    {
        this.preview = preview;
        FormBorderStyle = FormBorderStyle.None;
        ShowInTaskbar = false;
        TopMost = true;
        StartPosition = FormStartPosition.Manual;
        BackColor = Bg2;
        Opacity = 0.95;
        DoubleBuffered = true;
        Size = new Size(480, 640);
        Location = new Point(1300, 60);
        using (var rp = Round(new RectangleF(0, 0, Width, Height), 16)) Region = new Region(rp);

        const string g = "PASSES", x9 = "RISKY", m = "DISTANCE", i = "LIGHT", o = "TOOLS";
        // v0.3.3 (12-08): removed "bvhskin" — all 41 shaders in skip_bvhskin.txt were raster
        // compute skinning / VB+IB unpacking (CSComputeSkinningPedBlendShapes*, CSComputeSkinningPed*,
        // CSUnpackVB/IB), not RT/BVH; skipping it made characters headless.
        G(g, "fog", "Clouds and fog (all)", "All clouds and fog. Off: clear sky, big fps gain");
        // 12-04: 80 draws a frame for the shadows of power lines alone (1.65 ms timed); off by default.
        G(g, "cableshadow", "Cable shadows", "Shadows of power lines. Off: a bit faster, cables stay", true);
        // 12-05 (v0.3.2): ground fog, cloud data, far shadows and RT resolve start off (user's choice).
        G(x9, "fogvol", "Ground fog", "Low fog near the ground. Off: faster, may leave smears", true);
        G(x9, "cloudbake", "Cloud data + sky light", "Moving clouds and sky light. Off: clouds stop moving", true);
        // 12-05 (v0.3.2): on by default (user: no visible fps change; 12-04 timing: ray setup 3.8 ms, ray trace small).
        G(g, "sptrace", "Screen probes: ray trace", "Bounce light from what is on screen. Off: picture looks the same");
        G(g, "sprays", "Screen probes: ray setup", "Bounce light from what is on screen. Off: picture looks the same");
        // 12-04: filter + inject on by default (together under 1 ms a frame): off, cars lost their outside
        // (sebyoso2) and the player glowed at night (11-29).
        G(g, "spfilter", "Screen probes: filter", "Bounce light from what is on screen. Off: player glows at night");
        G(g, "spinject", "Screen probes: inject", "Bounce light from what is on screen. Off: car bodies can vanish");
        G(g, "probegather", "World probes: gather", "Bounce light from the world. On: more natural light indoors and in shade");
        G(g, "probes", "World probes (all)", "All bounce light. Off: shadows go flat, player glows at night");
        G(x9, "refl", "Reflections", "Mirror and glass reflections. Off: no fps gain, may smear");
        G(x9, "dof", "Blur, lens, skin light", "Depth blur, lens effects, skin glow. Off: no fps gain");
        G(x9, "water", "Water sim (breaks hair too)", "Water movement. Off: breaks hair and sea, no fps gain");
        G(x9, "shadow", "Shadows", "Sun and object shadows. Off: looks wrong, no fps gain");
        G(x9, "ao", "Ambient occlusion", "Soft dark in corners and creases. Off: no fps gain");
        G(x9, "farshadow", "Far shadows", "Shadows far away. Off: no fps gain", true);
        G(x9, "rt", "RT resolve", "Last step of ray-traced light. Off: no fps gain", true);
        // Defaults (12-04): launcher quality patches (SimoQualityPatches): lod 0.1, small 3.5, vehicle 1.5;
        // game step 67 = the title's own; WORLD x1 = the title's own; live values: engine defaults.
        // 12-08: the engine writes these three (live lines @lod_scale / @small_cull / @veh_cut, victory-gpu
        // title_tune.rs: value + the launcher patch's constant). The menu's own memory writes never stuck
        // (the value still read 3.5 after the menu set small object culling).
        all.Add(new Item { Page = m, Key = "lod", Live = "lod_scale", Name = "Object detail distance", Note = "How far trees, props and small details are drawn. HIGHER = more detail, slower", Steps = [0.05f, 0.1f, 0.15f, 0.25f, 0.35f, 0.5f, 0.75f, 1f, 1.5f] });
        Def("1"); // v0.3.3 (12-07): launcher patch writes 1.0 now (was 0.1)
        all.Add(new Item { Page = m, Key = "small", Live = "small_cull", Name = "Small object culling", Note = "Hides small objects far away. HIGHER = more hidden, faster", Steps = [0.5f, 1f, 1.5f, 2f, 2.5f, 3.5f, 5f, 7f] });
        Def("3.5");
        all.Add(new Item { Page = m, Key = "veh", Live = "veh_cut", Name = "Vehicle detail cut", Note = "Simpler car models far away. HIGHER = simpler cars, faster", Steps = [0f, 0.5f, 1f, 1.5f, 2f, 3f] });
        Def("1.5");
        // 12-05: tree and imposter quality (game settings +0x178 / +0x180; the launcher forced both to low).
        // Tree setters 0x5eb7870 / 0x5ebb990 and imposter setter 0x5eb78d0 write these per level (tables read
        // from the exe). Low tree quality = trees drawn at 0.1 of the object distance (live test with the user:
        // far trees came back at ultra, no fps change seen).
        Q(m, "treeq", "Tree quality", "Detail and draw distance of trees. 0 = low, 3 = ultra. HIGHER = trees stay longer",
            new long[] { 0x22436ff, 0x2243715 },
            (0x68bd13c, new[] { 0.075f, 0.075f, 0.225f, 0.3f }, false),
            (0x68bd138, new[] { 1f, 1f, 1.5f, 2f }, false),
            (0x7676558, new[] { 3f, 0f, 0f, 0f }, false),
            (0x8770148, new[] { 0f, 1f, 1f, 1f }, true),
            (0x6ba7c08, new[] { 0.1f, 0.4f, 1f, 1f }, false));
        Def("0");
        Q(m, "impq", "Imposter quality", "Flat stand-ins drawn for far trees. 0 = low, 3 = ultra. HIGHER = fewer gaps far away",
            new long[] { 0x224370a },
            (0x7676648, new[] { 0f, 0f, -1f, -1f }, false),
            (0x68bd134, new[] { 1f, 1f, 1f, 0f }, false));
        Def("0");
        all.Add(new Item { Page = m, Key = "step", Name = "Game speed at low fps (ms)",
            Note = "67 = the game's own: slow motion under 15 fps. 100+ = the world keeps real speed (idea: El1xr / Mandy)",
            GameStep = true, Steps = new[] { 67f, 100f, 125f, 200f } });
        // 12-05 (v0.3.2): 125 by default (untouched row = 125, not the game's 67 slow motion).
        Def("125");
        // 12-05 (v0.3.2): smoothed frame time (SmoothHook). Live test with the user: the jumps after a hitch went away.
        all.Add(new Item { Page = m, Key = "smooth", Name = "Smooth motion", Note = "1 = on: the world moves evenly after a hitch, no jumps. 0 = the game's own", Smooth = true, Steps = new[] { 0f, 1f } });
        Def("1");
        // 12-04 (live tests with the user): the title works out 32 LOD scales once a frame (0xa15e100 + 4 * index);
        // these rows multiply parts of them (LodHook). Index 29 (0xa15e174) took the far city outline away;
        // 0 and 11-17 follow the object detail distance (trees, props); 7 = vehicles; 1-2 = lights (car lamps
        // went and came back); 3-6, 8-10: nothing seen yet (test row).
        const string wd = "WORLD";
        void M(string key, string name, string note, int[] idx, params float[] s) { all.Add(new Item { Page = wd, Key = key, Name = name, Note = note, Mul = idx, Steps = s }); Def("x1"); }
        M("w_skyline", "Far city skyline", "The city outline far away. OFF = no far buildings, faster", new[] { 29 }, 0f, 0.01f, 0.05f, 0.25f, 0.5f, 1f, 2f);
        M("w_objects", "Trees and props", "How far trees and props show (on top of Object detail distance). LOWER = faster, more pop-in", new[] { 0, 11, 12, 13, 14, 15, 16, 17 }, 0.1f, 0.25f, 0.5f, 0.75f, 1f, 1.5f, 2f);
        M("w_vehicles", "Vehicles", "How far cars show. LOWER = faster, cars appear closer to you", new[] { 7 }, 0.1f, 0.25f, 0.5f, 0.75f, 1f, 1.5f, 2f);
        M("w_lights", "Light distance (test)", "How far lamps and car lights show. LOWER = faster, fewer lights far away", new[] { 1, 2 }, 0f, 0.1f, 0.25f, 0.5f, 1f, 1.5f, 2f);
        M("w_groupb", "Ground and road detail (test)", "Test row, effect not known yet. Change it and tell us what you see", new[] { 3, 4, 5, 6, 8, 9, 10 }, 0f, 0.1f, 0.25f, 0.5f, 1f, 1.5f, 2f);
        M("w_groupd", "Detail group D (test)", "Test row, effect not known yet. Change it and tell us what you see", new[] { 18, 19, 20, 21, 22, 23, 24, 25 }, 0f, 0.1f, 0.25f, 0.5f, 1f, 1.5f, 2f);
        M("w_groupe", "Detail group E (test)", "Test row, effect not known yet. Change it and tell us what you see", new[] { 26, 27, 28, 30, 31 }, 0f, 0.1f, 0.25f, 0.5f, 1f, 1.5f, 2f);
        L(i, "ambient", "Ambient light", "Light in shadows. HIGHER = brighter shadows", 0.3f, 0.6f, 0.8f, 1f, 1.3f, 1.6f, 2f, 3f);
        Def("1");
        L(i, "texmax", "Texture size limit", "Largest texture size. 1 = no limit. LOWER = blurrier, uses less video memory", 1f, 256f, 512f, 1024f, 2048f, 4096f);
        Def("1 (4 GB: 256)");
        L(i, "shade", "Crease shading", "Darkens folds and corners for depth. 0 = off", 0f, 0.3f, 0.6f, 1f);
        Def("1");
        // 12-02 (v0.2.8): live settings of the new exe (@sharpen, @fpscap, @pipewait).
        L(i, "sharpen", "Sharpening", "Sharper picture. 0 = off. HIGHER = sharper", 0f, 0.3f, 0.6f, 0.95f, 1.3f);
        Def("0");
        // 12-07 (user): 60 / 90 / 144 added (engine accepts 10-240 since then; the limit counts real frames,
        // frame gen's in-between frames come on top).
        L(i, "fpscap", "Frame limit", "Fps never goes above this, for a steadier picture. 0 = no limit", 0f, 20f, 25f, 30f, 60f, 90f, 144f);
        Def("0");
        L(o, "fps_wave", "FPS boost", "1 = on, 0 = off (back to v0.2.7 if the picture breaks)", 1f, 0f);
        Def("1");
        // v0.3.3 (12-08, user): every engine fps/stability switch that is live gets a row here, so a
        // picture problem is found by turning rows off while playing (no rebuild, no restart).
        const string bo = "BOOST";
        L(bo, "shader_replace", "Hand-written shaders", "Faster rewritten cloud, fog and light shaders. 1 = on, 0 = the game's own", 0f, 1f);
        Def("1");
        L(bo, "tables_fast", "Fast descriptor tables", "Less CPU time preparing each draw. 1 = on", 0f, 1f);
        Def("1");
        L(bo, "frame_view_cache", "Frame view cache", "Reuses texture views inside a frame. 1 = on", 0f, 1f);
        Def("1");
        L(bo, "placed_buf_fast", "Fast buffer views", "Less CPU time for buffer views. 1 = on", 0f, 1f);
        Def("1");
        L(bo, "view_cache_fine", "Fine view cache", "A changed texture only drops its own cached views. 1 = on", 0f, 1f);
        Def("1");
        L(bo, "ambient_fast", "Fast ambient light", "Faster ambient light pass on the card. 1 = on", 0f, 1f);
        Def("1");
        L(bo, "half_shadow", "Half-rate shadow maps", "Some shadow maps update every other frame. 1 = faster, but character shadows flicker", 0f, 1f);
        Def("0");
        L(bo, "clamp_fits", "Indirect fast path", "Cheaper check before indirect draws. 1 = on", 0f, 1f);
        Def("1");
        L(bo, "residency_priority", "Video memory priority", "Tells Windows what to keep on the card first. 1 = on", 0f, 1f);
        Def("1");
        L(bo, "tex_pace", "Texture upload pacing", "Spreads texture uploads over frames (less stutter when aiming). 1 = on", 0f, 1f);
        Def("1");
        L(bo, "lut_sampler_fix", "Color banding fix", "Smoother color grading. 1 = on", 0f, 1f);
        Def("1");
        L(bo, "trim_backoff", "Memory trim backoff", "Stops useless memory trims when the PC is full. 1 = on", 0f, 1f);
        Def("1");
        L(bo, "floor_gloss_fix", "Indoor shine fix", "Stops wet-looking floors and glowing eyes indoors. 1 = on", 0f, 1f);
        Def("1");
        L(bo, "ambient_safe", "Dark screen guard", "Stops the screen going black or brown when looking down. 1 = on", 0f, 1f);
        Def("1");
        L(bo, "ui_plane_fallback", "Menu draw fallback", "Draws the menu on the picture if its own layer fails (grey screen, no pause menu). 1 = on", 0f, 1f);
        Def("1");
        L(bo, "max_frame_dt", "Boat physics cap (ms)", "Boats jumping at low fps? Caps game time per frame. 0 = off; under 30 fps the game runs slower", 0f, 33f, 50f);
        Def("0");
        const string fl = "POP";
        G(fl, "hzbcpu", "CPU occluder image", "Objects vanishing? Stand still, turn this off: back = found it");
        G(fl, "hzb", "Occlusion map (all)", "Test only: off makes skin dark and patchy. Turn it back on after the test");
        G(fl, "cullprev", "Previous frame culling", "Objects vanishing? Stand still, turn this off: back = found it");
        const string cr = "CRASH";
        G(cr, "killfx", "Kill screen effect", "Effect that can crash the game. Off: safer", true);
        G(cr, "bloodcut", "Blood decal cut", "Effect that can crash the game. Off: safer");
        G(cr, "blooddecal", "Blood decal draw", "Effect that can crash the game. Off: safer");
        G(cr, "ptfxhit", "Hit particles", "Effect that can crash the game. Off: safer");
        const string sh = ShaderPage;
        I(sh, "Background prep progress", "boot/background precompile of used pipelines (made / total)",
            FormatPipePrep, () => !prepSeen ? 0 : prepCapped ? 2 : prepPending > 0 ? 2 : 1);
        A(sh, "Finish preparing pipelines now", "go back to the full wait screen until all remaining pipelines finish (zero hitches later)", () =>
        {
            if (prepSeen && prepPending <= 0) { Say(T("All pipelines are already prepared")); return; }
            prepFinishToken = Math.Max(prepFinishToken + 1, DateTimeOffset.UtcNow.ToUnixTimeSeconds());
            Apply();
            Say(T("Resuming full pipeline wait..."));
        });
        L(sh, "pipeprep_bg", "Background pipeline preparing", "1 = on: compile remaining used pipelines on low-priority threads after skip. 0 = pause", 0f, 1f);
        Def("1");
        I(sh, "Pipelines being made now", "made when the game shows a new effect or model; stutter ends at 0",
            () => tail.FpsSeen ? tail.BeingMade.ToString("N0", Inv) : "-", () => !tail.FpsSeen ? 0 : tail.BeingMade > 0 ? 2 : 1);
        I(sh, "Draws waiting (per frame)", "draws without a ready pipeline are skipped: missing hair/objects",
            () => tail.FpsSeen ? tail.Dropped.ToString("N0", Inv) : "-", () => !tail.FpsSeen ? 0 : tail.Dropped > 0 ? 3 : 1);
        L(sh, "nonlasting_wait", "Missing objects vs stutter", "How long a frame waits for new non-lasting shaders (ms). 50 = smooth, HIGHER = fewer missing objects, more stutter", 50f, 100f, 250f, 500f, 1000f, 2000f, 5000f);
        Def("50");
        I(sh, "Pipelines compiled new", "built from scratch by the driver this run (the slow kind)",
            () => tail.Made.ToString("N0", Inv), () => tail.Made > 0 ? 2 : 0);
        I(sh, "Loaded from cache", "ready from earlier runs (fast)",
            () => tail.Loaded.ToString("N0", Inv), () => tail.Loaded > 0 ? 1 : 0);
        I(sh, "Pipelines set up this run", "new + cached ones this session used",
            () => tail.Created.ToString("N0", Inv));
        I(sh, "Shaders translated this run", "Xbox shaders turned into PC shaders",
            () => tail.Translated.ToString("N0", Inv));
        I(sh, "Known from earlier runs", "pipelines / shaders seen on this PC before",
            () => tail.KnownPipes > 0 ? $"{tail.KnownPipes.ToString("N0", Inv)} / {tail.KnownShaders.ToString("N0", Inv)}" : "-");
        I(sh, "Shader cache on disk", "filled by Prepare; deleting it makes the first start very slow",
            () => cacheFiles < 0 ? "-" : $"{cacheFiles.ToString("N0", Inv)} · {(cacheBytes / 1048576.0).ToString("0", Inv)} MB", () => cacheFiles < 0 ? 0 : cacheFiles < 10000 ? 2 : 1);
        // 12-07: TIMING page (user: "hangi ms nereye gidiyor görelim"). Values come from the run log, updated about every 5 s.
        // 33 ms = 30 fps budget: rows over it are red, over half of it yellow.
        const string tm = "TIMING";
        bool seen() => tail.TSeen != default;
        string Ms(double v) => v.ToString("0.0", Inv) + " ms";
        int Budget(double v) => !seen() ? 0 : v > 33 ? 3 : v > 16 ? 2 : 1;
        I(tm, "Bottleneck now", "CPU = the card waits for us (settings do not help). GPU = the card is full (lower settings help)",
            () => !seen() ? "-" : tail.TCardIdle > 10 ? F("CPU (card idle {0} a frame)", Ms(tail.TCardIdle)) : T("GPU"),
            () => !seen() ? 0 : tail.TCardIdle > 10 ? 3 : 2);
        I(tm, "Frame", "time of one frame, fps and draws. 30 fps = 33 ms",
            () => !seen() ? "-" : $"{Ms(tail.TMs)} · {tail.TFps.ToString("0.0", Inv)} fps · {tail.Draws.ToString("N0", Inv)} draws", () => Budget(tail.TMs));
        I(tm, "GPU busy", "how full the graphics card is; the rest it waits for the CPU",
            () => !seen() ? "-" : $"{tail.TCardBusy.ToString("0", Inv)} % · {F("idle {0}", Ms(tail.TCardIdle))}", () => !seen() ? 0 : tail.TCardBusy > 90 ? 2 : 1);
        I(tm, "CPU: submit thread", "our main thread's work per frame (the frame cannot be faster than this)",
            () => !seen() ? "-" : Ms(tail.TSubmitMs), () => Budget(tail.TSubmitMs));
        I(tm, "CPU: preparing the frame", "what the frame waits for on the CPU before it can go to the card",
            () => !seen() ? "-" : Ms(tail.TPrep), () => Budget(tail.TPrep));
        I(tm, "Command translation", "Xbox draw calls turned into PC calls, all threads together (spread over the cores)",
            () => !seen() ? "-" : $"{tail.TThinCalls.ToString("N0", Inv)} · {Ms(tail.TThinMs)}", () => !seen() ? 0 : tail.TThinMs > 150 ? 3 : 2);
        I(tm, "Texture slot copy", "the game rewrites its texture address book every frame; we copy the new records",
            () => !seen() ? "-" : $"{Ms(tail.TSyncMs)} · {tail.TSyncNew.ToString("N0", Inv)} · {F("making {0}", Ms(tail.TSyncMaking))}", () => Budget(tail.TSyncMs));
        I(tm, "Heap buffers", "the game's shared buffers sent to the card", () => !seen() ? "-" : Ms(tail.THeapBuf), () => Budget(tail.THeapBuf));
        I(tm, "Copies", "data copied from the game's memory to the card",
            () => !seen() ? "-" : $"{Ms(tail.TCopies)} · {tail.TCopiesMb.ToString("0.0", Inv)} MB", () => Budget(tail.TCopies));
        I(tm, "Texture refresh", "changed textures read, decoded and sent (all threads)", () => !seen() ? "-" : Ms(tail.TTexMs), () => Budget(tail.TTexMs));
        I(tm, "Copy back from card", "results the game reads back from the graphics card",
            () => !seen() ? "-" : $"{Ms(tail.TCopyBack)} · {F("thread {0}", Ms(tail.TRelayMs))}", () => Budget(tail.TCopyBack));
        I(tm, "Memory guards", "times the game touched watched memory, and the wait for it",
            () => !seen() ? "-" : $"{tail.TGuardFaults.ToString("0", Inv)} · {Ms(tail.TGuardMs)}", () => Budget(tail.TGuardMs * 4));
        I(tm, "Shader writes checked", "card results compared on the CPU every frame",
            () => !seen() ? "-" : $"{tail.TShadowMb.ToString("0.0", Inv)} MB · {tail.TShadowRanges.ToString("0", Inv)}");
        I(tm, "Game waited at present", "the game's own threads standing still until we finish the frame",
            () => !seen() ? "-" : Ms(tail.TTitleWait), () => Budget(tail.TTitleWait));
        I(tm, "Frame times (median / 95% / worst)", "spread between frames; a big worst = hitches",
            () => tail.TPresMed <= 0 ? "-" : $"{tail.TPresMed.ToString("0", Inv)} / {tail.TPres95.ToString("0", Inv)} / {tail.TPresMax.ToString("0", Inv)} ms",
            () => tail.TPresMed <= 0 ? 0 : tail.TPresMax > 250 ? 3 : tail.TPresMax > 100 ? 2 : 1);
        L(o, "fg", "Frame generation", "Extra in-between frames (on the iGPU or the graphics card, as set in the launcher). 1 = off. Works only if frame gen is on in the launcher", 1f, 2f, 3f);
        Def("1");
        // v0.3.1 (12-05): under this real fps frame gen shows real frames only (in-between frames break up at 9-10 fps).
        L(o, "fg_min_fps", "Frame gen lowest fps", "Under this real fps, frame gen pauses (in-between frames look broken when fps is very low). 0 = never pause", 0f, 8f, 10f, 12f, 15f);
        Def("0"); // 0 = never pause (v0.3.1: with 12 low-fps players thought frame gen did not work)
        L(o, "audio", "Sound", "0 = off (saves some CPU), 1 = on", 0f, 1f);
        Def("1");
        A(o, "Take screenshot", "to desktop, no menu", Shot);
        ADyn(o, "lang", () => F("Language: {0}", Loc.NativeName(lang)), "switch language", () => { lang = Loc.Next(lang); SaveFile(Auto); });
        A(o, "Full image (all on)", "every pass runs", () => { foreach (var x in all.Where(x => x.IsGroup && x.Key != "killfx")) x.Off = false; Apply(); });
        // Balanced: screen probes, probes, reflections, shadows, AO and culling stay on (with them off the player glows
        // white at night); killfx off (GPU hang suspect). 12-01: the user's set (both 4 GB and 8 GB): RT character
        // skinning, world probe gather and depth of field back on (earlier note: probe gather off had fixed the night picture).
        // 12-02 (v0.2.8): world probe gather off again: with it on NPCs and the player get artifacts.
        // 12-03: clouds, fog, ground fog and cloud data stay ON in Balanced (user's choice).
        A(o, "Balanced preset", "RT, kill/blood effects off", () => { foreach (var x in all.Where(x => x.IsGroup)) x.Off = x.Key is "farshadow" or "rt" or "killfx" or "bloodcut" or "blooddecal" or "ptfxhit"; Apply(); });
        // 12-05 (v0.3.2, user): every WORLD row to its lowest step at once (far city, trees/props, vehicles, lights, test rows).
        A(o, "Ultra potato mode", "every WORLD setting at its lowest", () => { foreach (var x in all.Where(x => x.Mul != null)) x.At = 0; Apply(); });
        // 12-07 (user): one save slot is enough now that settings codes exist (slots 2 and 3 removed; their
        // files stay on disk untouched).
        foreach (var n in new[] { 1 })
        {
            ADyn(o, $"save_{n}", () => F("Save {0}", n), "stores the current set", () => { SaveFile(Slot(n)); Say(F("saved: {0}", n)); });
            ADyn(o, $"load_{n}", () => F("Load {0}", n), "loads the stored set", () => LoadSlot(n));
        }
        // 12-07 (user): players posted 10+ screenshots of the menu to share their settings. One line of text
        // instead: copy it, paste it in Discord; the other player copies it and pastes it here.
        A(o, "Copy settings code", "copies every setting as one line of text, to share in Discord", CopyCode);
        A(o, "Paste settings code", "loads a settings code copied from Discord", PasteCode);
        pages = all.Select(x => x.Page).Distinct().ToArray();
        if (preview) return;

        try
        {
            if (File.Exists(Auto)) LoadFile(Auto);
            else { done.Add(ProbeGatherOff); done.Add(ScreenProbesOn); done.Add(FgFollowLauncher); done.Add(ScreenProbeRaysOn); done.Add(RiskyOff); done.Add(PipeWait50); done.Add(BvhSkinRemoved); } // new state: the defaults hold these already
            if (migrated) Apply(); // rewrite skip.txt + modmenu.json once with the one-time change
        }
        catch (Exception e) { Say(e.Message); }
        if (Loc.FromOldWolfSettings(Local) is { Length: > 0 } launcherLang) lang = launcherLang;
        tail.Path = LogArg;
        timer.Tick += (_, _) => { try { Tick(); } catch (Exception e) { Say(e.Message); } Invalidate(); };
        timer.Start();
        hook = OnKey;
        W.SetWindowsHookEx(13, hook, W.GetModuleHandleW(null), 0);
        mouseHook = OnMouse;
        W.SetWindowsHookEx(14, mouseHook, W.GetModuleHandleW(null), 0);
    }

    string T(string key) => Loc.T(lang, key);
    string F(string key, params object[] args) => Loc.F(lang, key, args);
    string ItemName(Item x) => x.DynamicName != null ? x.DynamicName() : T(x.Name);
    static string Slot(int n) => Path.Combine(State, "modmenu_" + n + ".json");
    List<Item> Rows => all.Where(x => x.Page == pages[page]).ToList();
    void Say(string s) { info = s; infoTill = DateTime.Now.AddSeconds(5); }

    void Tick()
    {
        ticks++;
        Find();
        if (tail.Path == null && ticks % 40 == 1) tail.Path = NewestLog();
        if (ticks % 4 == 0) tail.Poll();
        if (ticks % 2 == 0) PollPipePrep();
        if (ticks % 120 == 1) CountCache();
    }

    string FormatPipePrep()
    {
        if (!prepSeen || prepTotal <= 0) return "-";
        string count = $"{Math.Min(prepMade, prepTotal).ToString("N0", Inv)} / {prepTotal.ToString("N0", Inv)}";
        if (prepCapped) return $"{count} (DxCache cap {prepDxCacheMb} MB)";
        if (prepState == "done" || prepPending <= 0) return $"{count} (Done)";
        if (prepState == "waiting") return prepEtaS >= 0 ? $"{count} (Waiting, ~{prepEtaS}s)" : $"{count} (Waiting)";
        if (!prepBg) return $"{count} (Paused)";
        return prepEtaS >= 0 ? $"{count} (BG, ~{prepEtaS}s)" : $"{count} (BG)";
    }

    void PollPipePrep()
    {
        try
        {
            if (!File.Exists(PipePrepFile)) { prepSeen = false; return; }
            string text = File.ReadAllText(PipePrepFile);
            string st = "";
            long made = 0, total = 0, pend = 0, eta = -1, dx = 0;
            bool bg = true, cap = false;
            foreach (var raw in text.Split('\n'))
            {
                var line = raw.Trim();
                int eq = line.IndexOf('=');
                if (eq <= 0) continue;
                string k = line[..eq], v = line[(eq + 1)..];
                switch (k)
                {
                    case "state": st = v; break;
                    case "made": long.TryParse(v, NumberStyles.Integer, Inv, out made); break;
                    case "total": long.TryParse(v, NumberStyles.Integer, Inv, out total); break;
                    case "pending": long.TryParse(v, NumberStyles.Integer, Inv, out pend); break;
                    case "eta_s": long.TryParse(v, NumberStyles.Integer, Inv, out eta); break;
                    case "bg": bg = v != "0"; break;
                    case "dxcache_mb": long.TryParse(v, NumberStyles.Integer, Inv, out dx); break;
                    case "capped": cap = v != "0"; break;
                }
            }
            prepState = st; prepMade = made; prepTotal = total; prepPending = pend;
            prepEtaS = eta; prepBg = bg; prepDxCacheMb = dx; prepCapped = cap;
            prepSeen = true;
        }
        catch { }
    }

    // --log verilmediyse: son 15 dakikada yazilmis en yeni victory_simo_*\run.log
    static string NewestLog()
    {
        var dirs = new[] { Path.Combine(Local, "OldWolf", "logs"), Path.Combine(Local, "RpfViewer", "boot") };
        return dirs.Where(Directory.Exists)
            .SelectMany(d => Directory.EnumerateDirectories(d, "victory_simo_*"))
            .Select(d => new FileInfo(Path.Combine(d, "run.log")))
            .Where(f => f.Exists && (DateTime.Now - f.LastWriteTime).TotalMinutes < 15)
            .OrderByDescending(f => f.LastWriteTime)
            .FirstOrDefault()?.FullName;
    }

    void CountCache()
    {
        if (counting) return;
        counting = true;
        Task.Run(() =>
        {
            try
            {
                var d = new DirectoryInfo(Path.Combine(CacheDir, "shaders"));
                long n = 0, b = 0;
                if (d.Exists) foreach (var f in d.EnumerateFiles("*", SearchOption.AllDirectories)) { n++; b += f.Length; }
                cacheFiles = d.Exists ? n : -1;
                cacheBytes = b;
            }
            catch { }
            counting = false;
        });
    }

    IntPtr OnKey(int c, IntPtr w, IntPtr l)
    {
        if (c >= 0 && game != IntPtr.Zero && W.GetForegroundWindow() == game)
        {
            int vk = Marshal.ReadInt32(l);
            int flags = Marshal.ReadInt32(l, 8);
            bool ext = (flags & 1) != 0;
            bool down = w == (IntPtr)0x100 || w == (IntPtr)0x104;
            // Alt / Ctrl / Win basiliyken (Alt+Tab, Ctrl+Shift+Esc, Win+...) hicbir tusu yutma: Windows'a gitsin.
            bool sys = (flags & 0x20) != 0                                   // LLKHF_ALTDOWN
                || (W.GetAsyncKeyState(0x11) & 0x8000) != 0                  // Ctrl
                || (W.GetAsyncKeyState(0x5B) & 0x8000) != 0                  // sol Win
                || (W.GetAsyncKeyState(0x5C) & 0x8000) != 0;                 // sag Win
            if (sys) return W.CallNextHookEx(IntPtr.Zero, c, w, l);
            if (vk == 0x2D || vk == 0x60 || vk == 0x30 || vk == 0x77) // Insert, Numpad 0, ust sira 0, F8 (numpad'siz klavyeler)
            {
                if (down) { open = !open; Visible = open; }
                return (IntPtr)1;
            }
            int k = Num(vk, ext);
            if (open && k >= 0)
            {
                if (down) BeginInvoke(() => Press(k));
                return (IntPtr)1;
            }
        }
        return W.CallNextHookEx(IntPtr.Zero, c, w, l);
    }

    // Menu acikken tusu numpad karsiligina cevirir, degilse -1. Numpad (NumLock acik/kapali) ve
    // numpad'siz klavyeler icin: ok tuslari, Enter, Tab / PageUp / PageDown. Kapaliyken hepsi oyuna gider.
    static int Num(int vk, bool ext)
    {
        if (vk >= 0x60 && vk <= 0x69) return vk - 0x60;
        return vk switch
        {
            0x26 => 8, 0x28 => 2, 0x25 => 4, 0x27 => 6, // oklar (numpad oklari da)
            0x0C => 5, 0x0D => 5,                        // numpad 5 (NumLock kapali), Enter
            0x24 when !ext => 7, 0x21 when !ext => 9,   // numpad 7 / 9 (NumLock kapali)
            0x21 => 7, 0x22 when ext => 9, 0x09 => 9,   // gercek PageUp / PageDown, Tab
            _ => -1
        };
    }

    void Press(int k)
    {
        var r = Rows;
        row = Math.Clamp(row, 0, r.Count - 1);
        var x = r[row];
        switch (k)
        {
            case 8: row = (row + r.Count - 1) % r.Count; break;
            case 2: row = (row + 1) % r.Count; break;
            case 7: page = (page + pages.Length - 1) % pages.Length; row = 0; break;
            case 9: page = (page + 1) % pages.Length; row = 0; break;
            case 5:
                if (x.Run != null) x.Run();
                else if (x.IsGroup) { x.Off = !x.Off; Apply(); }
                break;
            case 4:
            case 6:
                if (FgLocked(x)) Say(T("Frame gen is off: turn it on in the launcher"));
                else if (x.Steps != null)
                {
                    x.At = Math.Clamp((x.At < 0 ? Near(x) : x.At) + (k == 6 ? 1 : -1), 0, x.Steps.Length - 1);
                    Apply();
                }
                else if (x.IsGroup) { var o4 = new[] { 1, 4, 2, 0 }; x.Rate = o4[Math.Clamp(Array.IndexOf(o4, x.Rate) + (k == 6 ? 1 : -1), 0, 3)]; Apply(); }
                break;
        }
        Invalidate();
    }

    /// v0.3.1: the game runs and frame gen did not start (off in the launcher): the in-game switch can do nothing.
    bool FgLocked(Item x) => x.Live is "fg" or "fg_min_fps" && tail.FpsSeen && tail.FgStarted == 0;

    int Near(Item x)
    {
        float v = x.Mul != null ? 1f : x.Rva != 0 ? ReadF(x.Rva) ?? x.Steps[0] : 0.6f;
        return Enumerable.Range(0, x.Steps.Length).MinBy(n => Math.Abs(x.Steps[n] - v));
    }

    void Find()
    {
        var p = Process.GetProcessesByName(GameProcess).FirstOrDefault();
        if (p == null) { game = IntPtr.Zero; pid = 0; run = null; modBase = 0; if (Visible) Visible = false; return; }
        if (p.Id != pid) { pid = p.Id; modBase = 0; codeOk = false; run = null; hist.Clear(); }
        game = p.MainWindowHandle;
        var sb = new StringBuilder(256);
        W.GetWindowTextW(game, sb, 256);
        var mt = Regex.Match(sb.ToString(), @"([\d.]+) ms/frame");
        if (mt.Success)
        {
            ms = float.Parse(mt.Groups[1].Value, Inv);
            hist.Enqueue((DateTime.Now, ms));
            while (hist.Count > 0 && (DateTime.Now - hist.Peek().t).TotalSeconds > 10) hist.Dequeue();
        }
        if (modBase == 0)
            foreach (ProcessModule mod in p.Modules)
                if (mod.ModuleName.StartsWith("victory-image-b99f876b"))
                {
                    modBase = mod.BaseAddress.ToInt64();
                    modSize = mod.ModuleMemorySize;
                    var b = Read(0x1df504d, 8); // bildigimiz surum mu
                    codeOk = b != null && Convert.ToHexString(b) is "C5F81105AB913608" or "C5F81105AF913608";
                    break;
                }
        if (run == null) { run = SkipFile; Apply(); }
        if (!open) return;
        bool fg = W.GetForegroundWindow() == game;
        if (Visible != fg) Visible = fg;
        if (fg && W.GetWindowRect(game, out var r))
        {
            var q = new Point(r.Rt - Width - 16, r.T + 44);
            if (Location != q) Location = q;
        }
    }

    byte[] Read(long rva, int n)
    {
        var h = W.OpenProcess(0x410, false, pid);
        if (h == IntPtr.Zero) return null;
        var b = new byte[n];
        bool k = W.ReadProcessMemory(h, (IntPtr)(modBase + rva), b, (IntPtr)n, out _);
        W.CloseHandle(h);
        return k ? b : null;
    }

    float? ReadF(long rva)
    {
        if (!codeOk) return null;
        var b = Read(rva, 4);
        return b == null ? null : BitConverter.ToSingle(b);
    }

    bool WriteF(long rva, float v)
    {
        if (!codeOk) return false;
        var h = W.OpenProcess(0x438, false, pid);
        if (h == IntPtr.Zero) return false;
        bool k = W.WriteProcessMemory(h, (IntPtr)(modBase + rva), BitConverter.GetBytes(v), (IntPtr)4, out _);
        W.CloseHandle(h);
        return k;
    }

    /// Writes bytes over the title's code (the page is made writable for the write, then put back).
    bool WriteCode(long rva, byte[] bytes)
    {
        if (!codeOk) return false;
        var h = W.OpenProcess(0x438, false, pid);
        if (h == IntPtr.Zero) return false;
        var a = (IntPtr)(modBase + rva);
        bool k = W.VirtualProtectEx(h, a, (IntPtr)bytes.Length, 0x40, out uint old);
        k = k && W.WriteProcessMemory(h, a, bytes, (IntPtr)bytes.Length, out _);
        W.VirtualProtectEx(h, a, (IntPtr)bytes.Length, old, out _);
        W.FlushInstructionCache(h, a, (IntPtr)bytes.Length);
        W.CloseHandle(h);
        return k;
    }

    // WORLD page. Once a frame the title stores 32 LOD scales at 0xa15e100 (0x3e579f5..0x3e57a75); the last
    // store (vmovss [0xa15e128], xmm6, 8 bytes) becomes a jump to a few instructions of ours: that store, then
    // the 32 floats times our table (cave + 0x80; 1 = as the title has it), then back to 0x3e57a7d. xmm0/ymm0
    // is free there (both paths after it load xmm0 first). Found with the user 12-04.
    const long LodStore = 0x3e57a75, LodBack = 0x3e57a7d, LodBlock = 0xa15e100, LodStoreTo = 0xa15e128;
    const string LodStoreBytes = "C5FA1135AB663006";
    long cave;
    int cavePid;

    bool WriteAbs(long at, byte[] bytes)
    {
        var h = W.OpenProcess(0x438, false, pid);
        if (h == IntPtr.Zero) return false;
        bool k = W.WriteProcessMemory(h, (IntPtr)at, bytes, (IntPtr)bytes.Length, out _);
        W.CloseHandle(h);
        return k;
    }

    byte[] ReadAbs(long at, int n)
    {
        var h = W.OpenProcess(0x410, false, pid);
        if (h == IntPtr.Zero) return null;
        var b = new byte[n];
        bool k = W.ReadProcessMemory(h, (IntPtr)at, b, (IntPtr)n, out _);
        W.CloseHandle(h);
        return k ? b : null;
    }

    byte[] LodCaveCode(long at)
    {
        var c = new List<byte>();
        void Rip(byte[] op, long target)
        {
            long end = at + c.Count + op.Length + 4;
            c.AddRange(op);
            c.AddRange(BitConverter.GetBytes((int)(target - end)));
        }
        Rip(new byte[] { 0xC5, 0xFA, 0x11, 0x35 }, modBase + LodStoreTo);      // vmovss [0xa15e128], xmm6 (the store we replaced)
        for (int k = 0; k < 4; k++)
        {
            Rip(new byte[] { 0xC5, 0xFC, 0x10, 0x05 }, modBase + LodBlock + 32 * k); // vmovups ymm0, [block + 32k]
            Rip(new byte[] { 0xC5, 0xFC, 0x59, 0x05 }, at + 0x80 + 32 * k);         // vmulps ymm0, ymm0, [table + 32k]
            Rip(new byte[] { 0xC5, 0xFC, 0x11, 0x05 }, modBase + LodBlock + 32 * k); // vmovups [block + 32k], ymm0
        }
        c.Add(0xE9);                                                            // jmp 0x3e57a7d
        c.AddRange(BitConverter.GetBytes((int)(modBase + LodBack - (at + c.Count + 4))));
        return c.ToArray();
    }

    /// Puts the jump in once per game process (a menu started again finds its cave through the jump).
    bool LodHook()
    {
        if (!codeOk || modBase == 0) return false;
        if (cave != 0 && cavePid == pid) return true;
        var cur = Read(LodStore, 8);
        if (cur == null) return false;
        if (cur[0] == 0xE9)
        {
            long found = modBase + LodStore + 5 + BitConverter.ToInt32(cur, 1);
            var code = LodCaveCode(found);
            var there = ReadAbs(found, code.Length);
            if (there == null || !there.AsSpan().SequenceEqual(code)) return false;
            cave = found; cavePid = pid;
            return true;
        }
        if (Convert.ToHexString(cur) != LodStoreBytes) return false;
        var h = W.OpenProcess(0x438, false, pid);
        if (h == IntPtr.Zero) return false;
        long got = 0, from = (modBase + modSize + 0xFFFF) & ~0xFFFFL;
        // Within reach of a 32-bit jump: past the image first, then below it.
        for (long a = from; got == 0 && a < from + 0x60000000; a += 0x10000)
            got = (long)W.VirtualAllocEx(h, (IntPtr)a, (IntPtr)0x1000, 0x3000, 0x40);
        for (long a = (modBase - 0x10000) & ~0xFFFFL; got == 0 && a > modBase - 0x60000000; a -= 0x10000)
            got = (long)W.VirtualAllocEx(h, (IntPtr)a, (IntPtr)0x1000, 0x3000, 0x40);
        W.CloseHandle(h);
        if (got == 0) return false;
        var ones = new byte[128];
        for (int n = 0; n < 32; n++) BitConverter.GetBytes(1f).CopyTo(ones, 4 * n);
        if (!WriteAbs(got + 0x80, ones) || !WriteAbs(got, LodCaveCode(got))) return false;
        var jump = new byte[8];
        jump[0] = 0xE9;
        BitConverter.GetBytes((int)(got - (modBase + LodStore + 5))).CopyTo(jump, 1);
        jump[5] = jump[6] = jump[7] = 0x90;
        if (!WriteCode(LodStore, jump)) return false;
        cave = got; cavePid = pid;
        return true;
    }

    bool WriteLodTable()
    {
        var t = new float[32];
        Array.Fill(t, 1f);
        foreach (var x in all.Where(x => x.Mul != null && x.At >= 0))
            foreach (var n in x.Mul) t[n] = Math.Max(x.Steps[x.At], 0.0001f); // never 0: the title divides by some
        var b = new byte[128];
        for (int n = 0; n < 32; n++) BitConverter.GetBytes(t[n]).CopyTo(b, 4 * n);
        return WriteAbs(cave + 0x80, b);
    }

    // The game moves its world clamp(frame time, ..., 1/15 s) per frame (+0x2226040): below 15 fps the world runs
    // slow. The two loads of that ceiling (vmovss xmm, [rip+disp32]) are pointed at another constant the image has.
    // Places and constants from ProjectLeonida/mandy hooks.rs (after kylepelham/El1xr 9372c47f, GPL-3.0), 1.0.2.1.
    static readonly (long at, string op)[] StepLoads = { (0x2226045, "C5FA101D"), (0x2226833, "C5FA1005") };
    static readonly (int ms, float v, long rva)[] StepConsts = { (67, 1f / 15f, 0x6159ec0), (100, 0.1f, 0x6159dfc), (125, 0.125f, 0x615a6b8), (200, 0.2f, 0x6159f8c) };

    // Smooth motion (12-05, v0.3.2). The title takes its raw frame time once a frame at 0x22266d4
    // (vmulss xmm7, xmm0, [counter period]) and hands xmm7 to every clock (0x2226040, 9 calls). The jump there goes
    // to a cave that gives the clocks a smoothed time instead: give = S + K * (owed - S), S = average frame time
    // (A = 0.2), owed = real time not yet given (so the world loses no time), K = 0.6 (user's pick of 0.35/0.6/0.85).
    // Frames over 0.5 s (loading, pause) pass as they are. xmm1-5 are free there (a call follows).
    // Run victory_simo_082235: jumps after hitches gone (user), clock at 95-100 % of real time with game speed 200.
    const long SmoothAt = 0x22266d4, SmoothBack = 0x22266dc, SmoothPeriod = 0x9e4f5c0;
    const float SmoothA = 0.2f, SmoothK = 0.6f, SmoothMax = 0.5f;
    long smoothCave;
    int smoothPid;

    byte[] SmoothCaveCode(long at)
    {
        var c = new List<byte>();
        long sAvg = at + 0x100, owed = at + 0x104, a = at + 0x108, k = at + 0x10C, max = at + 0x110, flag = at + 0x120;
        void Rip(byte[] op, long target, byte tail = 0, bool hasTail = false)
        {
            long end = at + c.Count + op.Length + 4 + (hasTail ? 1 : 0);
            c.AddRange(op);
            c.AddRange(BitConverter.GetBytes((int)(target - end)));
            if (hasTail) c.Add(tail);
        }
        void B(params byte[] b) => c.AddRange(b);
        Rip(new byte[] { 0xC5, 0xFA, 0x59, 0x3D }, modBase + SmoothPeriod); // 00 vmulss xmm7, xmm0, [period] (replaced)
        Rip(new byte[] { 0x80, 0x3D }, flag, 0, true);                      // 08 cmp byte [flag], 0
        B(0x74, 0x7E);                                                      // 0f je done
        Rip(new byte[] { 0xC5, 0xFA, 0x10, 0x0D }, sAvg);                   // 11 vmovss xmm1, [S]
        B(0xC5, 0xE8, 0x57, 0xD2);                                          // 19 vxorps xmm2, xmm2, xmm2
        B(0xC5, 0xF8, 0x2E, 0xCA);                                          // 1d vucomiss xmm1, xmm2
        B(0x75, 0x04);                                                      // 21 jne +4 (S set)
        B(0xC5, 0xF8, 0x28, 0xCF);                                          // 23 vmovaps xmm1, xmm7 (first frame)
        Rip(new byte[] { 0xC5, 0xF8, 0x2E, 0x3D }, max);                    // 27 vucomiss xmm7, [max]
        B(0x77, 0x56);                                                      // 2f ja big
        Rip(new byte[] { 0xC5, 0xFA, 0x10, 0x1D }, owed);                   // 31 vmovss xmm3, [owed]
        B(0xC5, 0xE2, 0x58, 0xDF);                                          // 39 vaddss xmm3, xmm3, xmm7  owed += raw
        B(0xC5, 0xC2, 0x5C, 0xE1);                                          // 3d vsubss xmm4, xmm7, xmm1  raw - S
        Rip(new byte[] { 0xC5, 0xDA, 0x59, 0x25 }, a);                      // 41 vmulss xmm4, xmm4, [A]
        B(0xC5, 0xF2, 0x58, 0xCC);                                          // 49 vaddss xmm1, xmm1, xmm4  S += A (raw - S)
        Rip(new byte[] { 0xC5, 0xFA, 0x11, 0x0D }, sAvg);                   // 4d vmovss [S], xmm1
        B(0xC5, 0xE2, 0x5C, 0xE1);                                          // 55 vsubss xmm4, xmm3, xmm1  owed - S
        Rip(new byte[] { 0xC5, 0xDA, 0x59, 0x25 }, k);                      // 59 vmulss xmm4, xmm4, [K]
        B(0xC5, 0xF2, 0x58, 0xEC);                                          // 61 vaddss xmm5, xmm1, xmm4  give
        B(0xC5, 0xD2, 0x5D, 0xEB);                                          // 65 vminss xmm5, xmm5, xmm3  <= owed
        B(0xC5, 0xD2, 0x5F, 0xEA);                                          // 69 vmaxss xmm5, xmm5, xmm2  >= 0
        B(0xC5, 0xE2, 0x5C, 0xDD);                                          // 6d vsubss xmm3, xmm3, xmm5  owed -= give
        Rip(new byte[] { 0xC5, 0xE2, 0x5D, 0x1D }, max);                    // 71 vminss xmm3, xmm3, [max]
        Rip(new byte[] { 0xC5, 0xFA, 0x11, 0x1D }, owed);                   // 79 vmovss [owed], xmm3
        B(0xC5, 0xF8, 0x28, 0xFD);                                          // 81 vmovaps xmm7, xmm5
        B(0xEB, 0x08);                                                      // 85 jmp done
        Rip(new byte[] { 0xC5, 0xFA, 0x11, 0x15 }, owed);                   // 87 big: vmovss [owed], xmm2 (0)
        c.Add(0xE9);                                                        // 8f done: jmp back
        c.AddRange(BitConverter.GetBytes((int)(modBase + SmoothBack - (at + c.Count + 4))));
        return c.ToArray();
    }

    /// Puts the smooth-motion jump in once per game process and sets it on or off (a menu started again finds the cave
    /// through the jump; the cave from the live test tool has the same code).
    bool SmoothHook(bool on)
    {
        if (!codeOk || modBase == 0) return false;
        if (smoothCave == 0 || smoothPid != pid)
        {
            var cur = Read(SmoothAt, 8);
            if (cur == null) return false;
            if (cur[0] == 0xE9)
            {
                long found = modBase + SmoothAt + 5 + BitConverter.ToInt32(cur, 1);
                var code = SmoothCaveCode(found);
                var there = ReadAbs(found, code.Length);
                if (there == null || !there.AsSpan().SequenceEqual(code)) return false;
                smoothCave = found; smoothPid = pid;
            }
            else
            {
                if (Convert.ToHexString(cur, 0, 4) != "C5FA593D" || SmoothAt + 8 + BitConverter.ToInt32(cur, 4) != SmoothPeriod) return false;
                if (!on) return true; // nothing in yet: the game's own already
                var h = W.OpenProcess(0x438, false, pid);
                if (h == IntPtr.Zero) return false;
                long got = 0, from = (modBase + modSize + 0xFFFF) & ~0xFFFFL;
                for (long a = from; got == 0 && a < from + 0x60000000; a += 0x10000)
                    got = (long)W.VirtualAllocEx(h, (IntPtr)a, (IntPtr)0x1000, 0x3000, 0x40);
                for (long a = (modBase - 0x10000) & ~0xFFFFL; got == 0 && a > modBase - 0x60000000; a -= 0x10000)
                    got = (long)W.VirtualAllocEx(h, (IntPtr)a, (IntPtr)0x1000, 0x3000, 0x40);
                W.CloseHandle(h);
                if (got == 0) return false;
                if (!WriteAbs(got + 0x100, new byte[0x21]) || !WriteAbs(got, SmoothCaveCode(got))) return false;
                var jump = new byte[8];
                jump[0] = 0xE9;
                BitConverter.GetBytes((int)(got - (modBase + SmoothAt + 5))).CopyTo(jump, 1);
                jump[5] = jump[6] = jump[7] = 0x90;
                if (!WriteCode(SmoothAt, jump)) return false;
                smoothCave = got; smoothPid = pid;
            }
        }
        var tune = new byte[12];
        BitConverter.GetBytes(SmoothA).CopyTo(tune, 0);
        BitConverter.GetBytes(SmoothK).CopyTo(tune, 4);
        BitConverter.GetBytes(SmoothMax).CopyTo(tune, 8);
        return WriteAbs(smoothCave + 0x108, tune) && WriteAbs(smoothCave + 0x120, new byte[] { (byte)(on ? 1 : 0) });
    }

    bool SetGameStep(int ms)
    {
        if (!codeOk) return false;
        var c = StepConsts.FirstOrDefault(s => s.ms == ms);
        if (c.rva == 0) return false;
        // Every constant must hold its value, and each load must point at one of them: else this is another build.
        foreach (var s in StepConsts)
            if (Read(s.rva, 4) is not { } b || BitConverter.ToSingle(b) != s.v) return false;
        foreach (var (at, op) in StepLoads)
        {
            if (Read(at, 8) is not { } b || Convert.ToHexString(b, 0, 4) != op) return false;
            long target = at + 8 + BitConverter.ToInt32(b, 4);
            if (!StepConsts.Any(s => s.rva == target)) return false;
        }
        foreach (var (at, _) in StepLoads)
            if (!WriteCode(at + 4, BitConverter.GetBytes((int)(c.rva - (at + 8))))) return false;
        return true;
    }

    void Apply()
    {
        try
        {
            var t = new StringBuilder("# mod menu\n");
            foreach (var x in all.Where(x => x.IsGroup && x.Rate != 0))
            {
                var f = Path.Combine(Boot, "skip_" + x.Key + ".txt");
                if (File.Exists(f)) t.Append(x.Rate == 1 ? "%0\n" : "%" + x.Rate + "\n").Append(File.ReadAllText(f)).Append('\n'); else Say(F("missing: {0}", f));
            }
            foreach (var x in all.Where(x => x.Live != null && x.At >= 0)) t.Append('@').Append(x.Live).Append('=').Append(x.Steps[x.At].ToString(Inv)).Append('\n');
            if (prepFinishToken > 0) t.Append("@pipeprep_finish=").Append(prepFinishToken.ToString(Inv)).Append('\n');
            if (run != null || File.Exists(SkipFile)) { Directory.CreateDirectory(Path.GetDirectoryName(SkipFile)); File.WriteAllText(SkipFile, t.ToString()); }
            foreach (var x in all.Where(x => x.Rva != 0 && x.At >= 0 && modBase != 0))
            {
                if (!WriteF(x.Rva, x.Steps[x.At])) Say(F("write failed: {0}", ItemName(x)));
                // Kalite yamasi takiliysa (baslaticinin varsayilani) onun sabiti de: oyun geri yazinca da bizim deger kalsin.
                if (x.Imm != 0 && codeOk && Read(x.ImmAt, x.ImmHead.Length / 2) is { } head && Convert.ToHexString(head) == x.ImmHead)
                    WriteCode(x.Imm, BitConverter.GetBytes(x.Steps[x.At]));
            }
            foreach (var x in all.Where(x => x.QTab != null && x.At >= 0 && modBase != 0))
            {
                int q = (int)x.Steps[x.At];
                bool ok = true;
                foreach (var (rva, vals, isByte) in x.QTab)
                    ok &= isByte ? WriteAbs(modBase + rva, new[] { (byte)vals[q] }) : WriteF(rva, vals[q]);
                // The settings function reads the level at these sites; the launcher turned them into
                // "xor ecx, ecx" (low). "mov ecx, level" keeps the menu's level when the game applies settings again.
                foreach (long site in x.QSites)
                    if (codeOk && Read(site, 2) is { } b && (b[0] == 0xB9 || (b[0] == 0x31 && b[1] == 0xC9)))
                        ok &= WriteCode(site, new byte[] { 0xB9, (byte)q, 0, 0, 0, 0x90 });
                if (!ok) Say(F("write failed: {0}", ItemName(x)));
            }
            foreach (var x in all.Where(x => x.GameStep && modBase != 0))
                if (!SetGameStep(x.At >= 0 ? (int)x.Steps[x.At] : DefaultGameStepMs)) Say(F("write failed: {0}", ItemName(x)));
            foreach (var x in all.Where(x => x.Smooth && modBase != 0))
                if (!SmoothHook(x.At < 0 || x.Steps[x.At] == 1f)) Say(F("write failed: {0}", ItemName(x)));
            if (modBase != 0 && ((cave != 0 && cavePid == pid) || all.Any(x => x.Mul != null && x.At >= 0)))
                if (!LodHook() || !WriteLodTable()) Say(F("write failed: {0}", T("WORLD")));
            SaveFile(Auto);
            hist.Clear(); // ortalama yeni ayarla baslasin
        }
        catch (Exception e) { Say(e.Message); }
    }

    void SaveFile(string f)
    {
        var s = new Saved { En = lang == "en", Lang = lang, Done = done.ToList() };
        foreach (var x in all)
            if (x.IsGroup) { s.Skip[x.Key] = x.Off; s.Rate[x.Key] = x.Rate; }
            else if (x.Steps != null) s.Val[x.Key] = x.At;
        File.WriteAllText(f, JsonSerializer.Serialize(s));
    }

    void LoadFile(string f)
    {
        var s = JsonSerializer.Deserialize<Saved>(File.ReadAllText(f));
        if (f == Auto)
        {
            string savedLang = Loc.Normalize(s.Lang);
            if (!string.IsNullOrEmpty(savedLang)) lang = savedLang;
            else if (s.En.HasValue) lang = s.En.Value ? "en" : "tr";
        }
        // Eski kayitlar: bulut isinlari artik "bulut ve sis (hepsi)" icinde.
        if (!s.Skip.ContainsKey("fog") && s.Skip.TryGetValue("cloudmarch", out var old)) s.Skip["fog"] = old;
        foreach (var x in all)
            if (x.IsGroup) { if (s.Rate.TryGetValue(x.Key, out var rt)) x.Rate = rt; else if (s.Skip.TryGetValue(x.Key, out var b)) x.Off = b; }
            else if (x.Steps != null && s.Val.TryGetValue(x.Key, out var n)) x.At = Math.Clamp(n, -1, x.Steps.Length - 1);
        if (f != Auto) return;
        foreach (var d in s.Done ?? new()) done.Add(d);
        // v0.2.8: world probe gather on = artifacts on NPCs and the player (user 12-02); turn it off once for
        // everyone who saved a state before. They can turn it back on; it stays as they set it afterwards.
        if (done.Add(ProbeGatherOff) && all.FirstOrDefault(x => x.IsGroup && x.Key == "probegather") is { } pg)
        {
            pg.Off = true;
            migrated = true;
        }
        // v0.2.9 (12-04): the spots on people were not from this group (they stay with it off), and with it
        // off the phone screen was black (shader e07a678d3f79d4cd, now out of the group). Back on once.
        if (done.Add(ProbeGatherOn) && all.FirstOrDefault(x => x.IsGroup && x.Key == "probegather") is { } pgOn)
        {
            pgOn.Off = false;
            migrated = true;
        }
        // v0.2.9.2 (12-04): screen probe filter + inject on once (under 1 ms a frame together; off, car bodies
        // vanished and the player glowed at night). The two costly screen probe groups stay as they were.
        if (done.Add(ScreenProbesOn))
        {
            foreach (var sp in all.Where(x => x.IsGroup && x.Key is "spfilter" or "spinject"))
            {
                sp.Off = false;
                migrated = true;
            }
            // The new cable shadow group starts off for everyone (a saved state has no word on it).
            if (all.FirstOrDefault(x => x.IsGroup && x.Key == "cableshadow") is { } cs)
            {
                cs.Off = true;
                migrated = true;
            }
        }
        // v0.3.2 (12-05): screen probe ray trace + ray setup on once (they were off by default; the user sees no
        // fps change with them on).
        if (done.Add(ScreenProbeRaysOn))
        {
            foreach (var sp in all.Where(x => x.IsGroup && x.Key is "sptrace" or "sprays" && x.Off))
            {
                sp.Off = false;
                migrated = true;
            }
        }
        // v0.3.2 (12-05): RISKY tab's first two (ground fog, cloud data + sky light) and last two (far shadows,
        // RT resolve) off once, as the new defaults.
        if (done.Add(RiskyOff))
        {
            foreach (var rk in all.Where(x => x.IsGroup && x.Key is "fogvol" or "cloudbake" or "farshadow" or "rt" && !x.Off))
            {
                rk.Off = true;
                migrated = true;
            }
        }
        // v0.3.1 (12-05): the POP tab's "Occlusion map (all)" is a test switch, but the menu keeps it, and with
        // it off the skin goes dark and patchy (Kaz, RX 580 8 GB; the user saw the same). Back on once.
        if (done.Add(OcclusionMapOn) && all.FirstOrDefault(x => x.IsGroup && x.Key == "hzb") is { } hzb && hzb.Off)
        {
            hzb.Off = false;
            migrated = true;
        }
        // v0.3.1 (12-05): a saved "Frame generation" = 1 (off) kept frame gen off even when the launcher turned it
        // on ("frame gen does nothing"). Forget a saved 1 once, so the launcher's choice counts again.
        if (done.Add(FgFollowLauncher) && all.FirstOrDefault(x => x.Live == "fg") is { At: >= 0 } fg && fg.Steps[fg.At] == 1f)
        {
            fg.At = -1;
            migrated = true;
        }
        // SMOOTH1: move non-lasting pipeline wait default from 500 ms to 50 ms once.
        if (done.Add(PipeWait50) && all.FirstOrDefault(x => x.Live == "nonlasting_wait") is { } pw)
        {
            pw.At = 0; // 50 ms
            migrated = true;
        }
        // v0.3.3 (12-08): bvhskin skipped raster ped blendshape skinning and VB/IB unpack
        // (CSComputeSkinningPedBlendShapes*, CSUnpackVB/IB), making characters headless.
        // Group removed; drop from saved state and rewrite skip.txt once. Also turn cullprev
        // and hzb back on once if saved off (both off breaks pre-skinned meshlet culling).
        if (done.Add(BvhSkinRemoved))
        {
            s.Skip.Remove("bvhskin");
            s.Rate.Remove("bvhskin");
            if (all.FirstOrDefault(x => x.IsGroup && x.Key == "cullprev") is { Off: true } cp)
                cp.Off = false;
            if (all.FirstOrDefault(x => x.IsGroup && x.Key == "hzb") is { Off: true } hzb2)
                hzb2.Off = false;
            migrated = true;
        }
    }

    // Settings code: "OW1:" + base64 of the deflated JSON of the same set Save/Load keep (skips, rates, values;
    // no language, no one-time changes). Keys, not positions, so a code from another version still loads what
    // both versions know.
    const string CodePrefix = "OW1:";

    void CopyCode()
    {
        // Rate alone carries each group (Off = Rate 1), so Skip stays empty to keep the code short.
        var s = new Saved { Done = null };
        foreach (var x in all)
            if (x.IsGroup) s.Rate[x.Key] = x.Rate;
            else if (x.Steps != null) s.Val[x.Key] = x.At; // -1 (default) too, so the receiver gets the default back
        var json = JsonSerializer.SerializeToUtf8Bytes(s, new JsonSerializerOptions { DefaultIgnoreCondition = System.Text.Json.Serialization.JsonIgnoreCondition.WhenWritingNull });
        using var packed = new MemoryStream();
        using (var z = new System.IO.Compression.DeflateStream(packed, System.IO.Compression.CompressionLevel.SmallestSize)) z.Write(json);
        try
        {
            Clipboard.SetText(CodePrefix + Convert.ToBase64String(packed.ToArray()));
            Say(T("settings code copied, paste it in Discord"));
        }
        catch (Exception e) { Say(e.Message); }
    }

    void PasteCode()
    {
        string text;
        try { text = Clipboard.ContainsText() ? Clipboard.GetText() : ""; }
        catch (Exception e) { Say(e.Message); return; }
        // The code may sit inside a longer Discord message: take the base64 run after the prefix.
        var m = Regex.Match(text ?? "", @"OW1:([A-Za-z0-9+/=]+)");
        if (!m.Success) { Say(T("no settings code in the clipboard")); return; }
        Saved s;
        try
        {
            using var z = new System.IO.Compression.DeflateStream(new MemoryStream(Convert.FromBase64String(m.Groups[1].Value)), System.IO.Compression.CompressionMode.Decompress);
            using var json = new MemoryStream();
            z.CopyTo(json);
            s = JsonSerializer.Deserialize<Saved>(json.ToArray());
        }
        catch { Say(T("this settings code is broken, copy it again")); return; }
        if (s == null) { Say(T("this settings code is broken, copy it again")); return; }
        foreach (var x in all)
            if (x.IsGroup) { if (s.Rate.TryGetValue(x.Key, out var rt)) x.Rate = rt; else if (s.Skip.TryGetValue(x.Key, out var b)) x.Off = b; }
            else if (x.Steps != null && s.Val.TryGetValue(x.Key, out var n)) x.At = Math.Clamp(n, -1, x.Steps.Length - 1);
        Apply();
        Say(T("settings code loaded"));
    }

    void LoadSlot(int n)
    {
        if (!File.Exists(Slot(n))) { Say(F("{0} is empty", n)); return; }
        LoadFile(Slot(n));
        Apply();
        Say(F("loaded: {0}", n));
    }

    void Shot()
    {
        if (game == IntPtr.Zero || !W.GetWindowRect(game, out var r)) return;
        using var b = new Bitmap(r.Rt - r.L, r.B - r.T);
        using (var g = Graphics.FromImage(b)) { var dc = g.GetHdc(); W.PrintWindow(game, dc, 2); g.ReleaseHdc(dc); }
        var f = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.Desktop), $"gta6_rx580_{ms:0}ms_{DateTime.Now:HHmmss}.png");
        b.Save(f, ImageFormat.Png);
        Say(Path.GetFileName(f));
    }

    // ---- cizim ----

    static GraphicsPath Round(RectangleF r, float rad)
    {
        var p = new GraphicsPath();
        float d = rad * 2;
        p.AddArc(r.X, r.Y, d, d, 180, 90);
        p.AddArc(r.Right - d, r.Y, d, d, 270, 90);
        p.AddArc(r.Right - d, r.Bottom - d, d, d, 0, 90);
        p.AddArc(r.X, r.Bottom - d, d, d, 90, 90);
        p.CloseFigure();
        return p;
    }

    static void Fill(Graphics g, Color c, RectangleF r, float rad)
    {
        using var p = Round(r, rad);
        using var b = new SolidBrush(c);
        g.FillPath(b, p);
    }

    static Color ToneColor(int t) => t switch { 1 => Good, 2 => Warn, 3 => Bad, _ => Neutral };

    static bool HasArabic(string s) => !string.IsNullOrEmpty(s) && s.Any(c => c >= '\u0600' && c <= '\u06FF');

    // Renkli kapsul: deger yazisi (LTR'de sagdan, RTL'de soldan hizali)
    static void Pill(Graphics g, string s, Font f, Color fg, float anchor, float y, float h, bool arrows = false, bool rtl = false, StringFormat rtlFmt = null)
    {
        var sz = g.MeasureString(s, f);
        float w = sz.Width + 18;
        float rx = rtl ? anchor : anchor - w;
        var r = new RectangleF(rx, y + (h - 22) / 2, w, 22);
        Fill(g, Color.FromArgb(40, fg), r, 11);
        using var b = new SolidBrush(fg);
        if (rtl && rtlFmt != null && HasArabic(s))
            g.DrawString(s, f, b, new RectangleF(r.X, r.Y + (22 - sz.Height) / 2, r.Width, sz.Height + 2), rtlFmt);
        else
            g.DrawString(s, f, b, r.X + 9, r.Y + (22 - sz.Height) / 2);
        if (arrows)
        {
            using var a = new SolidBrush(Color.FromArgb(150, fg));
            g.DrawString("‹", f, a, r.X - 14, r.Y + (22 - sz.Height) / 2);
            g.DrawString("›", f, a, r.Right + 3, r.Y + (22 - sz.Height) / 2);
        }
    }

    void Draw(Graphics g)
    {
        g.SmoothingMode = SmoothingMode.AntiAlias;
        g.TextRenderingHint = TextRenderingHint.AntiAliasGridFit;
        int Wd = Width, Ht = Height;
        bool rtl = Rtl;
        using var sfRtl = new StringFormat(StringFormatFlags.DirectionRightToLeft) { Alignment = StringAlignment.Near };
        using var sfRtlCenter = new StringFormat(StringFormatFlags.DirectionRightToLeft) { Alignment = StringAlignment.Center };
        using var sfLtr = new StringFormat();
        var sf = rtl ? sfRtl : sfLtr;
        using (var bg = new LinearGradientBrush(new Rectangle(0, 0, Wd, Ht), Bg1, Bg2, 90f)) g.FillRectangle(bg, 0, 0, Wd, Ht);
        using (var edge = new Pen(Line)) using (var rp = Round(new RectangleF(0.5f, 0.5f, Wd - 1, Ht - 1), 16)) g.DrawPath(edge, rp);

        using var fTitle = new Font("Segoe UI Semibold", 8.5f);
        using var fBig = new Font("Segoe UI Semibold", 20f);
        using var fRow = new Font("Segoe UI", 10.5f);
        using var fVal = new Font("Segoe UI Semibold", 9f);
        using var fSmall = new Font("Segoe UI", 8.5f);
        using var fTab = new Font("Segoe UI Semibold", 8f);
        using var accent = new SolidBrush(Accent);
        using var text = new SolidBrush(TextC);
        using var dim = new SolidBrush(Dim);

        // ust: baslik + fps
        float avg = hist.Count > 0 ? hist.Average(h => h.ms) : ms;
        string fps = ms > 0 ? (1000 / Math.Max(avg, 1)).ToString("0.0", Inv) : "--";
        var fpsSz = g.MeasureString(fps, fBig);
        string unit = "fps";
        var unitSz = g.MeasureString(unit, fSmall);
        string sub = ms > 0 ? $"{avg.ToString("0.0", Inv)} ms · {T("10 s average")}" : T("waiting for the game");
        if (rtl)
        {
            var titleSz = g.MeasureString("OLD WOLF", fTitle);
            g.DrawString("OLD WOLF", fTitle, accent, Wd - 18 - titleSz.Width, 16);
            g.DrawString(T("mod menu"), fSmall, dim, new RectangleF(130, 16.5f, Wd - 18 - titleSz.Width - 134, 20), sfRtl);
            using (var fb = new SolidBrush(ms <= 0 ? Dim : avg < 50 ? Good : avg < 85 ? Warn : Bad)) g.DrawString(fps, fBig, fb, 18, 6);
            g.DrawString(unit, fSmall, dim, 18 + fpsSz.Width - 4, 22);
            g.DrawString(sub, fSmall, dim, new RectangleF(130, 36, Wd - 148, 20), sfRtl);
        }
        else
        {
            g.DrawString("OLD WOLF", fTitle, accent, 18, 16);
            g.DrawString(T("mod menu"), fSmall, dim, 18 + g.MeasureString("OLD WOLF", fTitle).Width, 16.5f);
            float fpsX = Wd - 18 - unitSz.Width - fpsSz.Width + 4;
            using (var fb = new SolidBrush(ms <= 0 ? Dim : avg < 50 ? Good : avg < 85 ? Warn : Bad)) g.DrawString(fps, fBig, fb, fpsX, 6);
            g.DrawString(unit, fSmall, dim, Wd - 18 - unitSz.Width, 22);
            g.DrawString(sub, fSmall, dim, 18, 36);
        }

        // kare suresi grafigi (son 10 sn)
        var gr = new RectangleF(18, 58, Wd - 36, 28);
        Fill(g, Color.FromArgb(14, 255, 255, 255), gr, 6);
        var pts = hist.ToArray();
        if (pts.Length > 1)
        {
            float top = Math.Max(100, pts.Max(p => p.ms));
            var now = DateTime.Now;
            var line = pts.Select(p => new PointF(
                gr.Right - 4 - (float)((now - p.t).TotalSeconds / 10.0) * (gr.Width - 8),
                gr.Bottom - 3 - Math.Min(p.ms / top, 1f) * (gr.Height - 6))).ToArray();
            var clip = g.Clip;
            g.SetClip(gr, CombineMode.Intersect);
            using (var area = new GraphicsPath())
            {
                area.AddLines(line);
                area.AddLine(line[^1].X, gr.Bottom - 2, line[0].X, gr.Bottom - 2);
                area.CloseFigure();
                using var ab = new SolidBrush(Color.FromArgb(46, Accent));
                g.FillPath(ab, area);
            }
            using (var lp = new Pen(Accent, 1.6f)) g.DrawLines(lp, line);
            g.Clip = clip;
        }
        else
        {
            using var dp = new Pen(Color.FromArgb(50, 255, 255, 255)) { DashStyle = DashStyle.Dash };
            g.DrawLine(dp, gr.X + 6, gr.Y + gr.Height / 2, gr.Right - 6, gr.Y + gr.Height / 2);
        }

        // sekmeler (sigmazsa alt satira)
        float tx = rtl ? Wd - 18 : 18, ty = 98;
        tabHits.Clear();
        rowHits.Clear();
        for (int n = 0; n < pages.Length; n++)
        {
            string s = T(pages[n]);
            float w = g.MeasureString(s, fTab).Width + 12;
            RectangleF r;
            if (rtl)
            {
                if (tx - w < 18) { tx = Wd - 18; ty += 30; }
                r = new RectangleF(tx - w, ty, w, 24);
                tx -= w + 4;
            }
            else
            {
                if (tx + w > Wd - 18) { tx = 18; ty += 30; }
                r = new RectangleF(tx, ty, w, 24);
                tx += w + 4;
            }
            tabHits.Add((r, n));
            if (n == page)
            {
                Fill(g, Accent, r, 12);
                using var dark = new SolidBrush(Color.FromArgb(24, 18, 12));
                if (rtl) g.DrawString(s, fTab, dark, new RectangleF(r.X, r.Y + 4.5f, r.Width, 18), sfRtlCenter);
                else g.DrawString(s, fTab, dark, r.X + 6, r.Y + 4.5f);
            }
            else
            {
                Fill(g, Color.FromArgb(18, 255, 255, 255), r, 12);
                if (rtl) g.DrawString(s, fTab, dim, new RectangleF(r.X, r.Y + 4.5f, r.Width, 18), sfRtlCenter);
                else g.DrawString(s, fTab, dim, r.X + 6, r.Y + 4.5f);
            }
        }
        float y = ty + 36;

        // SHADERS sayfasi: durum karti
        if (pages[page] == ShaderPage)
        {
            bool noLog = !preview && tail.Path == null;
            bool building = tail.FpsSeen && (tail.BeingMade > 0 || tail.Dropped > 0);
            var card = new RectangleF(18, y, Wd - 36, 58);
            Fill(g, Card, card, 10);
            Color sc = noLog || !tail.FpsSeen ? Dim : building ? Warn : Good;
            bool making = tail.BeingMade > 0;
            string head = noLog ? T("No game log found")
                : !tail.FpsSeen ? T("Waiting for the game...")
                : making ? T("Building pipelines")
                : building ? T("Some draws have no pipeline")
                : T("All pipelines ready");
            string sub2 = noLog ? T("start the game from Old Wolf")
                : making ? F("{0} in progress · objects may be missing", tail.BeingMade)
                : building ? F("{0} draws a frame skipped, none being built", tail.Dropped)
                : tail.FpsSeen ? T("no stutter from shader building") : "";
            using var hb = new SolidBrush(sc);
            using var fh = new Font("Segoe UI Semibold", 11f);
            if (rtl)
            {
                using (var dot = new SolidBrush(sc)) g.FillEllipse(dot, card.Right - 23, card.Y + 15, 9, 9);
                g.DrawString(head, fh, hb, new RectangleF(card.X + 12, card.Y + 8, card.Width - 42, 22), sfRtl);
                g.DrawString(sub2, fSmall, dim, new RectangleF(card.X + 12, card.Y + 30, card.Width - 42, 20), sfRtl);
            }
            else
            {
                using (var dot = new SolidBrush(sc)) g.FillEllipse(dot, card.X + 14, card.Y + 15, 9, 9);
                g.DrawString(head, fh, hb, card.X + 30, card.Y + 8);
                g.DrawString(sub2, fSmall, dim, card.X + 30, card.Y + 30);
            }
            var bar = new RectangleF(card.X + 14, card.Bottom - 7, card.Width - 28, 3);
            Fill(g, Color.FromArgb(22, 255, 255, 255), bar, 1.5f);
            if (making)
            {
                float seg = bar.Width * 0.28f;
                float t = (float)(DateTime.Now.TimeOfDay.TotalMilliseconds % 1600 / 1600.0);
                float x0 = bar.X + (bar.Width + seg) * t - seg;
                var s = RectangleF.Intersect(bar, new RectangleF(x0, bar.Y, seg, bar.Height));
                if (s.Width > 1) Fill(g, Warn, s, 1.5f);
            }
            else if (building) Fill(g, Color.FromArgb(150, Warn), bar, 1.5f);
            else if (tail.FpsSeen && !noLog) Fill(g, Good, bar, 1.5f);
            y += 68;
        }

        // satirlar
        var rows = Rows;
        // 30 px a row, less on full pages (TOOLS) so the last rows stay above the note card.
        int rh = Math.Clamp((int)((Ht - 134 - y) / Math.Max(rows.Count, 1)), 22, 30);
        for (int n = 0; n < rows.Count; n++, y += rh)
        {
            var it = rows[n];
            bool on = n == row;
            rowHits.Add((new RectangleF(12, y, Wd - 24, rh - 2), n));
            if (on)
            {
                Fill(g, SelBg, new RectangleF(12, y, Wd - 24, rh - 2), 8);
                Fill(g, Accent, new RectangleF(rtl ? Wd - 15 : 12, y + 6, 3, rh - 14), 1.5f);
            }
            bool locked = FgLocked(it);
            using (var nb = new SolidBrush(locked ? Dim : on ? TextC : Color.FromArgb(200, TextC)))
            {
                if (rtl) g.DrawString(ItemName(it), fRow, nb, new RectangleF(130, y + 5, Wd - 154, rh - 4), sfRtl);
                else g.DrawString(ItemName(it), fRow, nb, 24, y + 5);
            }
            float anchor = rtl ? 24 : Wd - 24;
            if (it.Run != null)
                g.DrawString(rtl ? "‹" : "›", fRow, on ? accent : dim, rtl ? 24 : anchor - 8, y + 4);
            else if (it.Info != null)
                Pill(g, it.Info(), fVal, ToneColor(it.Tone()), anchor, y, rh - 2, false, rtl, sfRtlCenter);
            else if (it.IsGroup)
            {
                string v = it.Off ? T("OFF") : it.Rate > 1 ? "1/" + it.Rate : T("ON");
                float pillAnchor = rtl ? anchor + (on ? 12 : 0) : anchor - (on ? 12 : 0);
                Pill(g, v, fVal, it.Off ? Bad : it.Rate > 1 ? Warn : Good, pillAnchor, y, rh - 2, on, rtl, sfRtlCenter);
            }
            else if (locked)
                Pill(g, T("OFF"), fVal, Neutral, anchor, y, rh - 2, false, rtl, sfRtlCenter);
            else
            {
                string v = it.Mul != null && it.At >= 0 ? (it.Steps[it.At] == 0 ? T("OFF") : "x" + it.Steps[it.At].ToString("0.##", Inv))
                    : it.At >= 0 ? it.Steps[it.At].ToString("0.##", Inv) : it.Rva != 0 ? (ReadF(it.Rva)?.ToString("0.##", Inv) ?? "-") : T("default");
                float pillAnchor = rtl ? anchor + (on ? 12 : 0) : anchor - (on ? 12 : 0);
                Pill(g, v, fVal, it.At >= 0 ? Accent : Neutral, pillAnchor, y, rh - 2, on, rtl, sfRtlCenter);
            }
        }

        // aciklama karti
        var note = new RectangleF(18, Ht - 128, Wd - 36, 80);
        Fill(g, Card, note, 10);
        if (row < rows.Count)
        {
            var cur = rows[row];
            using var nb = new SolidBrush(Color.FromArgb(205, 210, 220));
            string noteText = FgLocked(cur)
                ? T("Frame gen was started off. Turn it on in the launcher (Frame generation), then start the game again.")
                : T(cur.Note);
            g.DrawString(noteText, fSmall, nb, new RectangleF(note.X + 12, note.Y + 7, note.Width - 24, 50), sf);
            // 12-04 (user): the default under every note, so a changed value can be put back.
            string def = cur.IsGroup ? T(cur.DefOff ? "OFF" : "ON") : cur.Def;
            if (def != null)
                g.DrawString(F("Default: {0}", def), fSmall, accent, new RectangleF(note.X + 12, note.Bottom - 22, note.Width - 24, 18), sf);
        }

        // alt: tuslar ya da mesaj
        float fy = Ht - 36;
        if (DateTime.Now < infoTill)
        {
            using var ob = new SolidBrush(Accent);
            g.DrawString(info, fSmall, ob, new RectangleF(18, fy + 3, Wd - 36, 20), sf);
            return;
        }
        var keys = new[] { ("0 F8", T("show")), ("↑↓", T("move")), ("←→", T("change")), ("Enter", T("select")), ("Tab", T("page")) };
        float totalW = 0;
        var widths = new (float kw, float lw)[keys.Length];
        for (int idx = 0; idx < keys.Length; idx++)
        {
            widths[idx] = (g.MeasureString(keys[idx].Item1, fTab).Width + 8, g.MeasureString(keys[idx].Item2, fSmall).Width);
            totalW += widths[idx].kw + widths[idx].lw + 4;
        }
        float gap = Math.Clamp((Wd - 36 - totalW) / Math.Max(keys.Length - 1, 1), 2f, 8f);
        float kx = 18;
        for (int idx = 0; idx < keys.Length; idx++)
        {
            var (k, label) = keys[idx];
            var (kw, lw) = widths[idx];
            var kr = new RectangleF(kx, fy, kw, 20);
            Fill(g, Color.FromArgb(30, 255, 255, 255), kr, 5);
            g.DrawString(k, fTab, text, kr.X + 4, kr.Y + 3);
            kx += kw + 3;
            if (rtl) g.DrawString(label, fSmall, dim, new RectangleF(kx, fy + 2, lw + 2, 18), sfRtl);
            else g.DrawString(label, fSmall, dim, kx, fy + 2);
            kx += lw + gap;
        }
    }

    protected override void OnPaint(PaintEventArgs e) => Draw(e.Graphics);

    // Fare (oyun fareyi kilitlemediginde, F1 ile fare bakisi kapaliyken). Pencere tiklama gecirir;
    // menunun ustundeki tiklamalari bu kanca alir ve yutar, yoksa oyun sol tiki "A" (onay/kosma) sayar.
    IntPtr OnMouse(int c, IntPtr w, IntPtr l)
    {
        int msg = (int)w;
        if (c >= 0 && open && Visible && msg is 0x201 or 0x202 or 0x204 or 0x205 or 0x207 or 0x208 or 0x20A)
        {
            var pt = new Point(Marshal.ReadInt32(l), Marshal.ReadInt32(l, 4));
            if (Bounds.Contains(pt))
            {
                var p = new Point(pt.X - Left, pt.Y - Top);
                if (msg == 0x201) BeginInvoke(() => Click(p, false));
                else if (msg == 0x204) BeginInvoke(() => Click(p, true));
                else if (msg == 0x20A) { int d = (short)(Marshal.ReadInt32(l, 8) >> 16); BeginInvoke(() => Wheel(p, d)); }
                return (IntPtr)1;
            }
        }
        return W.CallNextHookEx(IntPtr.Zero, c, w, l);
    }

    // sekmeye tikla = sayfa; satira tikla = sec; degere sol tik = ac/kapa ya da arttir, sag tik = azalt.
    void Click(Point p, bool right)
    {
        foreach (var (r, n) in tabHits)
            if (r.Contains(p)) { page = n; row = 0; Invalidate(); return; }
        foreach (var (r, n) in rowHits)
            if (r.Contains(p) && n < Rows.Count)
            {
                row = n;
                var x = Rows[n];
                bool onValue = Rtl ? p.X < 160 : p.X > Width - 160;
                if (x.Run != null && !right) Press(5);
                else if (onValue && x.IsGroup) Press(right ? 6 : 5);
                else if (onValue && x.Steps != null) Press(right ? 4 : 6);
                else Invalidate();
                return;
            }
    }

    // tekerlek bir satirin ustunde = degeri degistir.
    void Wheel(Point p, int delta)
    {
        foreach (var (r, n) in rowHits)
            if (r.Contains(p) && n < Rows.Count)
            {
                row = n;
                var x = Rows[n];
                if (x.Steps != null || x.IsGroup) Press(delta > 0 ? 6 : 4);
                else Invalidate();
                return;
            }
    }

    // Ornek verilerle cizer (tasarim icin, oyunsuz).
    void RenderPreview(string file, int pg, string previewLang)
    {
        lang = string.IsNullOrEmpty(previewLang) ? "en" : previewLang;
        page = Math.Clamp(pg, 0, pages.Length - 1);
        row = 1;
        var now = DateTime.Now;
        var rnd = new Random(7);
        for (int k = 40; k >= 0; k--) hist.Enqueue((now.AddSeconds(-k * 0.25), 62 + (float)(rnd.NextDouble() * 14) + (k % 13 == 0 ? 30 : 0)));
        ms = hist.Last().ms;
        if (LogArg != null)
        {
            // gercek log + onbellek ile (ayristirma testi)
            tail.Path = LogArg;
            tail.Poll();
            counting = false;
            CountCache();
            while (counting || cacheFiles < 0 && Directory.Exists(Path.Combine(CacheDir, "shaders"))) Thread.Sleep(50);
        }
        else
        {
            tail.FpsSeen = true; tail.BeingMade = 37; tail.Dropped = 12; tail.Made = 26; tail.Loaded = 6740; tail.Created = 2234; tail.Translated = 4747; tail.KnownPipes = 88971; tail.KnownShaders = 19160;
            cacheFiles = 25717; cacheBytes = 960L << 20;
        }
        all.First(x => x.Key == "sprays").Rate = 2;
        all.First(x => x.Key == "lod").At = 3;
        using var bmp = new Bitmap(Width, Height);
        using (var g = Graphics.FromImage(bmp)) { g.Clear(Color.FromArgb(60, 70, 80)); g.SetClip(Region, CombineMode.Replace); Draw(g); }
        bmp.Save(file, ImageFormat.Png);
    }

    [STAThread]
    static void Main()
    {
        string pv = Arg("preview", null);
        if (pv != null)
        {
            ApplicationConfiguration.Initialize();
            using var m = new Menu(true);
            string pl = Loc.Normalize(Arg("lang", null));
            if (string.IsNullOrEmpty(pl)) pl = Environment.GetCommandLineArgs().Contains("--tr") ? "tr" : "en";
            m.RenderPreview(pv, int.Parse(Arg("page", "0"), Inv), pl);
            return;
        }
        using var one = new Mutex(true, "victory-rx580-modmenu", out var first);
        if (!first) return;
        ApplicationConfiguration.Initialize();
        Application.Run(new Menu());
    }
}
