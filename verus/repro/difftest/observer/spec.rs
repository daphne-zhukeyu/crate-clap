//! Generated inputs: command definitions as sequences of builder calls, and argument vectors.
//! Everything here is independent of either crate.

/// splitmix64: small, deterministic, no dependency.
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed)
    }
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    pub fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    pub fn chance(&mut self, percent: u64) -> bool {
        self.next() % 100 < percent
    }
    pub fn pick<'a, T>(&mut self, xs: &'a [T]) -> &'a T {
        &xs[self.below(xs.len())]
    }
}

/// One builder call on an `Arg`.
#[derive(Clone, Debug)]
pub enum ArgOp {
    Short(char),
    Long(String),
    Alias(String),
    VisibleAlias(String),
    ShortAlias(char),
    VisibleShortAlias(char),
    Aliases(Vec<String>),
    VisibleAliases(Vec<String>),
    Action(u8),
    NumArgs(usize, usize),
    NumArgsFrom(usize),
    NumArgsExact(usize),
    ValueName(String),
    ValueNames(Vec<String>),
    Required(bool),
    Global(bool),
    Hide(bool),
    Last(bool),
    Exclusive(bool),
    Help(String),
    LongHelp(String),
    DefaultValue(String),
    DefaultValues(Vec<String>),
    DefaultMissingValue(String),
    ValueDelimiter(char),
    ValueTerminator(String),
    RequireEquals(bool),
    AllowHyphenValues(bool),
    AllowNegativeNumbers(bool),
    TrailingVarArg(bool),
    Index(usize),
    IgnoreCase(bool),
    ConflictsWith(String),
    ConflictsWithAll(Vec<String>),
    Requires(String),
    OverridesWith(String),
    RequiredUnlessPresent(String),
    RequiredUnlessPresentAny(Vec<String>),
    RequiredIfEq(String, String),
    DefaultValueIf(String, String, String),
    Group(String),
    DisplayOrder(usize),
    HelpHeading(Option<String>),
    NextLineHelp(bool),
    HidePossibleValues(bool),
    HideDefaultValue(bool),
    HideShortHelp(bool),
    HideLongHelp(bool),
    ValueParser(u8),
    Raw(bool),
}

#[derive(Clone, Debug)]
pub struct ArgSpec {
    pub id: String,
    pub ops: Vec<ArgOp>,
}

#[derive(Clone, Debug)]
pub struct GroupSpec {
    pub id: String,
    pub args: Vec<String>,
    pub required: bool,
    pub multiple: bool,
    pub requires: Vec<String>,
    pub conflicts: Vec<String>,
}

/// One builder call on a `Command`. (`Styles`, `Color` and `HelpTemplate` need the `color` and
/// `help` features; without them the driver skips those calls.)
#[derive(Clone, Debug)]
#[cfg_attr(not(feature = "default-config"), allow(dead_code))]
pub enum CmdOp {
    Version(String),
    LongVersion(String),
    Author(String),
    About(Option<String>),
    LongAbout(String),
    BeforeHelp(String),
    AfterHelp(String),
    BeforeLongHelp(String),
    AfterLongHelp(String),
    BinName(String),
    DisplayName(String),
    OverrideUsage(String),
    Setting(u8, bool),
    ShortFlag(char),
    LongFlag(String),
    Alias(String),
    VisibleAlias(String),
    ShortFlagAlias(char),
    VisibleShortFlagAlias(char),
    LongFlagAlias(String),
    VisibleLongFlagAlias(String),
    Aliases(Vec<String>),
    VisibleAliases(Vec<String>),
    DisplayOrder(usize),
    NextDisplayOrder(Option<usize>),
    NextHelpHeading(Option<String>),
    SubcommandValueName(String),
    SubcommandHelpHeading(String),
    Arg(ArgSpec),
    Group(GroupSpec),
    Subcommand(Box<CmdSpec>),
    Defer,
    Styles(u8),
    TermWidth(usize),
    MaxTermWidth(usize),
    Color(u8),
    HelpTemplate(String),
    Name(String),
}

#[derive(Clone, Debug)]
pub struct CmdSpec {
    pub name: String,
    pub ops: Vec<CmdOp>,
}

/// Number of `Command` boolean settings `driver::apply_setting` knows.
pub const N_SETTINGS: u8 = 27;
/// Number of `ArgAction`s `driver::action` knows.
pub const N_ACTIONS: u8 = 9;
/// Number of value parsers `driver::value_parser` knows.
pub const N_PARSERS: u8 = 10;

const WORDS: &[&str] = &[
    "alpha", "beta", "gamma", "delta", "input", "output", "verbose", "config", "name", "mode",
    "level", "file", "path", "count", "debug", "quiet", "force", "all", "x", "long-name",
];
const SHORTS: &[char] = &[
    'a', 'b', 'c', 'd', 'e', 'f', 'g', 'i', 'j', 'k', 'l', 'm', 'n', 'o', 'p', 'q', 'r', 's', 't',
    'u', 'v', 'w', 'x', 'y', 'z', 'A', 'B', 'C', '1', 'é',
];
const TEXTS: &[&str] = &[
    "Does a thing",
    "A longer description that spans enough words to need wrapping when the terminal is narrow enough to force it",
    "Line one\nLine two",
    "",
    "Unicode: über naïve façade",
    "{bin} uses {usage}",
];
pub const VALUES: &[&str] = &[
    "a", "b", "1", "0", "255", "256", "-1", "-5", "9", "10", "true", "false", "yes", "no", "on",
    "off", "fast", "slow", "medium", "FAST", "x y", "", "-", "--", "ü", "a,b", "a,b,c", "=",
    "/tmp/p", "3.5",
];

fn word(rng: &mut Rng) -> String {
    let w = rng.pick(WORDS).to_string();
    if rng.chance(30) { format!("{w}{}", rng.below(4)) } else { w }
}

/// Names for subcommand aliases and flags: usually distinct from argument names and siblings.
fn sub_word(rng: &mut Rng) -> String {
    if rng.chance(5) { word(rng) } else { format!("{}-{}", rng.pick(WORDS), 10 + rng.below(90)) }
}

/// Short flags for subcommands: usually from letters the arguments don't use.
fn sub_short(rng: &mut Rng) -> char {
    if rng.chance(5) { *rng.pick(SHORTS) } else { *rng.pick(&['D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L', 'M', 'N', 'O', 'P']) }
}

fn text(rng: &mut Rng) -> String {
    rng.pick(TEXTS).to_string()
}

/// What kind of argument is being generated. Calls that clap's debug-build checks reject for
/// that kind are dropped, except for a few "anything goes" arguments, so that most commands
/// build and get parsed while the panicking paths are still exercised.
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Positional,
    Flag,
    Value,
}

fn allowed(op: &ArgOp, kind: Kind) -> bool {
    use ArgOp::*;
    match kind {
        Kind::Positional => !matches!(
            op,
            Short(_) | Long(_) | Alias(_) | VisibleAlias(_) | ShortAlias(_) | VisibleShortAlias(_)
                | Aliases(_) | VisibleAliases(_) | Action(_) | RequireEquals(_) | Global(_)
        ),
        Kind::Value => !matches!(op, Index(_) | Last(_) | TrailingVarArg(_) | Raw(_) | Action(_)),
        Kind::Flag => !matches!(
            op,
            Index(_) | Last(_) | TrailingVarArg(_) | Raw(_) | Action(_) | NumArgs(..) | NumArgsFrom(_)
                | NumArgsExact(_) | ValueName(_) | ValueNames(_) | DefaultValue(_) | DefaultValues(_)
                | DefaultMissingValue(_) | ValueDelimiter(_) | ValueTerminator(_) | RequireEquals(_)
                | ValueParser(_) | AllowHyphenValues(_) | AllowNegativeNumbers(_) | IgnoreCase(_)
                | DefaultValueIf(..) | HidePossibleValues(_) | HideDefaultValue(_)
        ),
    }
}

/// A short name, usually one no other argument of the command uses yet.
fn short(rng: &mut Rng, used: &mut Vec<char>, anything: bool) -> char {
    let free: Vec<char> = SHORTS.iter().copied().filter(|c| !used.contains(c)).collect();
    let c = if free.is_empty() || anything || rng.chance(4) { *rng.pick(SHORTS) } else { *rng.pick(&free) };
    used.push(c);
    c
}

fn gen_arg(rng: &mut Rng, id: String, others: &[String], groups: &[String], shorts: &mut Vec<char>) -> ArgSpec {
    let mut ops = Vec::new();
    let kind = match rng.below(10) {
        0..=2 => Kind::Positional,
        3..=6 => Kind::Value,
        _ => Kind::Flag,
    };
    let anything = rng.chance(4);
    if kind != Kind::Positional {
        let long = rng.chance(75);
        if long {
            ops.push(ArgOp::Long(if rng.chance(90) { id.clone() } else { word(rng) }));
        }
        if !long || rng.chance(45) {
            ops.push(ArgOp::Short(short(rng, shorts, anything)));
        }
    }
    match kind {
        // SetTrue, Count, SetFalse, Help, HelpShort, HelpLong, Version
        Kind::Flag => ops.push(ArgOp::Action(*rng.pick(&[2, 2, 2, 2, 2, 4, 4, 4, 3, 3, 5, 6, 7, 8]))),
        Kind::Value => {
            if rng.chance(40) {
                ops.push(ArgOp::Action(rng.below(2) as u8)); // Set, Append
            }
        }
        // Append (multiple occurrences) on a positional that isn't the last one needs care
        Kind::Positional => {
            if rng.chance(30) {
                ops.push(ArgOp::Action(if rng.chance(85) { 0 } else { 1 }));
            }
        }
    }
    let others: Vec<&String> = others.iter().filter(|o| **o != id).collect();
    let n = rng.below(7);
    for _ in 0..n {
        let pick_other = |rng: &mut Rng| -> String {
            if others.is_empty() || rng.chance(1) { word(rng) } else { (*rng.pick(&others)).clone() }
        };
        let which = rng.below(50);
        // references to other arguments only when there are others (or for "anything" arguments)
        if (33..=40).contains(&which) && others.is_empty() && !anything {
            continue;
        }
        let op = match which {
            0 => ArgOp::Alias(word(rng)),
            1 => ArgOp::VisibleAlias(word(rng)),
            2 => ArgOp::ShortAlias(short(rng, shorts, anything)),
            3 => ArgOp::VisibleShortAlias(short(rng, shorts, anything)),
            4 => {
                if rng.chance(50) { ArgOp::Aliases(vec![word(rng), word(rng)]) } else { ArgOp::VisibleAliases(vec![word(rng)]) }
            }
            5 | 6 | 7 => ArgOp::Action(rng.below(N_ACTIONS as usize) as u8),
            8 => {
                let a = rng.below(4);
                ArgOp::NumArgs(a, a + rng.below(4))
            }
            9 => ArgOp::NumArgsFrom(rng.below(3)),
            10 => ArgOp::NumArgsExact(rng.below(4)),
            11 => ArgOp::ValueName(word(rng).to_uppercase()),
            12 => ArgOp::ValueNames(vec![word(rng).to_uppercase(), word(rng).to_uppercase()]),
            13 | 14 => ArgOp::Required(rng.chance(50)),
            15 => ArgOp::Global(rng.chance(50)),
            16 => ArgOp::Hide(rng.chance(50)),
            17 => ArgOp::Last(rng.chance(50)),
            18 => ArgOp::Exclusive(rng.chance(50)),
            19 | 20 => ArgOp::Help(text(rng)),
            21 => ArgOp::LongHelp(text(rng)),
            22 => ArgOp::DefaultValue(rng.pick(VALUES).to_string()),
            23 => ArgOp::DefaultValues(vec![rng.pick(VALUES).to_string(), rng.pick(VALUES).to_string()]),
            24 => ArgOp::DefaultMissingValue(rng.pick(VALUES).to_string()),
            25 => ArgOp::ValueDelimiter(*rng.pick(&[',', ':', ' '])),
            26 => ArgOp::ValueTerminator(rng.pick(&[";", "--", "end"]).to_string()),
            27 => ArgOp::RequireEquals(rng.chance(50)),
            28 => ArgOp::AllowHyphenValues(rng.chance(50)),
            29 => ArgOp::AllowNegativeNumbers(rng.chance(50)),
            30 => ArgOp::TrailingVarArg(rng.chance(50)),
            31 => ArgOp::Index(1 + rng.below(4)),
            32 => ArgOp::IgnoreCase(rng.chance(50)),
            33 => ArgOp::ConflictsWith(pick_other(rng)),
            34 => ArgOp::ConflictsWithAll(vec![pick_other(rng), pick_other(rng)]),
            35 => ArgOp::Requires(pick_other(rng)),
            36 => ArgOp::OverridesWith(pick_other(rng)),
            37 => ArgOp::RequiredUnlessPresent(pick_other(rng)),
            38 => ArgOp::RequiredUnlessPresentAny(vec![pick_other(rng), pick_other(rng)]),
            39 => ArgOp::RequiredIfEq(pick_other(rng), rng.pick(VALUES).to_string()),
            40 => ArgOp::DefaultValueIf(pick_other(rng), rng.pick(VALUES).to_string(), rng.pick(VALUES).to_string()),
            41 => {
                if groups.is_empty() { ArgOp::Group(word(rng)) } else { ArgOp::Group(rng.pick(groups).clone()) }
            }
            42 => ArgOp::DisplayOrder(rng.below(5)),
            43 => ArgOp::HelpHeading(if rng.chance(70) { Some(rng.pick(&["Options", "Advanced", "Misc"]).to_string()) } else { None }),
            44 => ArgOp::NextLineHelp(rng.chance(50)),
            45 => ArgOp::HidePossibleValues(rng.chance(50)),
            46 => ArgOp::HideDefaultValue(rng.chance(50)),
            47 => ArgOp::HideShortHelp(rng.chance(50)),
            48 => ArgOp::ValueParser(rng.below(N_PARSERS as usize) as u8),
            _ => {
                if rng.chance(50) { ArgOp::HideLongHelp(rng.chance(50)) } else { ArgOp::Raw(rng.chance(50)) }
            }
        };
        // positionals: explicit indices and multiple values are rarely valid unless placed carefully
        let multi = matches!(op, ArgOp::NumArgsFrom(_) | ArgOp::NumArgs(..) | ArgOp::Action(1) | ArgOp::ValueNames(_) | ArgOp::Required(true));
        if kind == Kind::Positional && multi && !anything && rng.chance(75) {
            continue;
        }
        if matches!(op, ArgOp::Index(_)) && !anything {
            continue;
        }
        if anything || allowed(&op, kind) {
            ops.push(op);
        }
    }
    ArgSpec { id, ops }
}

pub fn gen_cmd(rng: &mut Rng, depth: usize) -> CmdSpec {
    gen_cmd_named(rng, depth, "prog".to_string())
}

fn gen_cmd_named(rng: &mut Rng, depth: usize, name: String) -> CmdSpec {
    let mut ops = Vec::new();
    let mut shorts: Vec<char> = Vec::new();
    let mut sub_index = 0usize;
    let mut sub_name = |rng: &mut Rng| {
        sub_index += 1;
        // distinct among siblings, except now and then
        if rng.chance(4) { word(rng) } else { format!("{}{sub_index}", rng.pick(WORDS)) }
    };
    let n_args = rng.below(if depth == 0 { 7 } else { 4 });
    let n_sub = if depth < 2 { rng.below(if depth == 0 { 4 } else { 2 }) } else { 0 };
    let group_ids: Vec<String> = (0..rng.below(2)).map(|i| format!("grp{i}")).collect();
    let mut arg_ids: Vec<String> = Vec::new();
    for i in 0..n_args {
        let id = if rng.chance(85) { format!("{}{i}", rng.pick(WORDS)) } else { rng.pick(WORDS).to_string() };
        arg_ids.push(id);
    }
    let mut steps = rng.below(8);
    let mut args_left = arg_ids.clone();
    let mut subs_left = n_sub;
    let mut groups_left = group_ids.clone();
    while steps > 0 || !args_left.is_empty() || subs_left > 0 || !groups_left.is_empty() {
        let r = rng.below(10);
        if r < 4 && !args_left.is_empty() {
            let id = args_left.remove(0);
            ops.push(CmdOp::Arg(gen_arg(rng, id, &arg_ids, &group_ids, &mut shorts)));
            continue;
        }
        if r == 4 && subs_left > 0 {
            subs_left -= 1;
            let name = sub_name(rng);
            ops.push(CmdOp::Subcommand(Box::new(gen_cmd_named(rng, depth + 1, name))));
            continue;
        }
        if r == 5 && !groups_left.is_empty() {
            let id = groups_left.remove(0);
            let members: Vec<String> = arg_ids.iter().filter(|_| rng.chance(50)).cloned().collect();
            ops.push(CmdOp::Group(GroupSpec {
                id,
                args: members,
                required: rng.chance(30),
                multiple: rng.chance(50),
                requires: if rng.chance(20) && !arg_ids.is_empty() { vec![rng.pick(&arg_ids).clone()] } else { vec![] },
                conflicts: if rng.chance(20) && !arg_ids.is_empty() { vec![rng.pick(&arg_ids).clone()] } else { vec![] },
            }));
            continue;
        }
        if steps == 0 {
            // only structural items left; add them in order
            if let Some(id) = (!args_left.is_empty()).then(|| args_left.remove(0)) {
                ops.push(CmdOp::Arg(gen_arg(rng, id, &arg_ids, &group_ids, &mut shorts)));
            } else if subs_left > 0 {
                subs_left -= 1;
                let name = sub_name(rng);
            ops.push(CmdOp::Subcommand(Box::new(gen_cmd_named(rng, depth + 1, name))));
            } else if let Some(id) = (!groups_left.is_empty()).then(|| groups_left.remove(0)) {
                ops.push(CmdOp::Group(GroupSpec { id, args: arg_ids.clone(), required: false, multiple: true, requires: vec![], conflicts: vec![] }));
            }
            continue;
        }
        steps -= 1;
        let op = match rng.below(40) {
            0 => CmdOp::Version(rng.pick(&["1.0", "2.3.4", "0.1.0-beta"]).to_string()),
            1 => CmdOp::LongVersion("1.0\nbuilt today".to_string()),
            2 => CmdOp::Author("Some One <one@example.com>".to_string()),
            3 | 4 => CmdOp::About(if rng.chance(85) { Some(text(rng)) } else { None }),
            5 => CmdOp::LongAbout(text(rng)),
            6 => CmdOp::BeforeHelp(text(rng)),
            7 => CmdOp::AfterHelp(text(rng)),
            8 => CmdOp::BeforeLongHelp(text(rng)),
            9 => CmdOp::AfterLongHelp(text(rng)),
            10 => CmdOp::BinName(word(rng)),
            11 => CmdOp::DisplayName(word(rng)),
            12 => CmdOp::OverrideUsage("prog [OPTIONS] <X>".to_string()),
            13..=20 => CmdOp::Setting(rng.below(N_SETTINGS as usize) as u8, rng.chance(80)),
            21 => CmdOp::ShortFlag(sub_short(rng)),
            22 => CmdOp::LongFlag(sub_word(rng)),
            23 => CmdOp::Alias(sub_word(rng)),
            24 => CmdOp::VisibleAlias(sub_word(rng)),
            25 => CmdOp::ShortFlagAlias(sub_short(rng)),
            26 => CmdOp::VisibleShortFlagAlias(sub_short(rng)),
            27 => CmdOp::LongFlagAlias(sub_word(rng)),
            28 => CmdOp::VisibleLongFlagAlias(sub_word(rng)),
            29 => CmdOp::Aliases(vec![sub_word(rng), sub_word(rng)]),
            30 => CmdOp::VisibleAliases(vec![sub_word(rng)]),
            31 => CmdOp::DisplayOrder(rng.below(5)),
            32 => CmdOp::NextDisplayOrder(if rng.chance(80) { Some(rng.below(1000)) } else { None }),
            33 => CmdOp::NextHelpHeading(if rng.chance(70) { Some(rng.pick(&["Options", "Advanced", "Misc"]).to_string()) } else { None }),
            34 => CmdOp::SubcommandValueName("CMD".to_string()),
            35 => CmdOp::SubcommandHelpHeading("Things".to_string()),
            36 => CmdOp::Defer,
            37 => {
                if rng.chance(50) { CmdOp::Styles(rng.below(2) as u8) } else { CmdOp::Color(rng.below(3) as u8) }
            }
            38 => {
                if rng.chance(50) { CmdOp::TermWidth(rng.below(120)) } else { CmdOp::MaxTermWidth(20 + rng.below(100)) }
            }
            _ => {
                if rng.chance(50) {
                    CmdOp::HelpTemplate(rng.pick(&["{name} {version}\n{usage}\n{all-args}", "{before-help}{about-with-newline}\n{usage-heading} {usage}\n\n{all-args}{after-help}", "{bin} {author} {tab}"]).to_string())
                } else {
                    CmdOp::Name(word(rng))
                }
            }
        };
        ops.push(op);
    }
    // `ArgAction::Version` needs a version; usually provide one
    let version_action = ops.iter().any(|o| matches!(o, CmdOp::Arg(a) if a.ops.iter().any(|x| matches!(x, ArgOp::Action(8)))));
    let has_version = ops.iter().any(|o| matches!(o, CmdOp::Version(_) | CmdOp::LongVersion(_)));
    let propagates = ops.iter().any(|o| matches!(o, CmdOp::Setting(5, true)));
    if (version_action || propagates) && !has_version && rng.chance(90) {
        ops.push(CmdOp::Version("3.1.4".to_string()));
    }
    CmdSpec { name, ops }
}

/// Names a command definition makes available on the command line (flags, values, subcommands).
#[derive(Default)]
struct Vocab {
    shorts: Vec<char>,
    longs: Vec<String>,
    subs: Vec<String>,
}

fn collect(spec: &CmdSpec, v: &mut Vocab) {
    for op in &spec.ops {
        match op {
            CmdOp::Arg(a) => {
                for o in &a.ops {
                    match o {
                        ArgOp::Short(c) | ArgOp::ShortAlias(c) | ArgOp::VisibleShortAlias(c) => v.shorts.push(*c),
                        ArgOp::Long(l) | ArgOp::Alias(l) | ArgOp::VisibleAlias(l) => v.longs.push(l.clone()),
                        _ => {}
                    }
                }
            }
            CmdOp::Subcommand(s) => {
                v.subs.push(s.name.clone());
                for o in &s.ops {
                    match o {
                        CmdOp::Alias(a) | CmdOp::VisibleAlias(a) | CmdOp::Name(a) => v.subs.push(a.clone()),
                        CmdOp::ShortFlag(c) => v.subs.push(format!("-{c}")),
                        CmdOp::LongFlag(l) => v.subs.push(format!("--{l}")),
                        _ => {}
                    }
                }
                collect(s, v);
            }
            _ => {}
        }
    }
}

/// Command-line vocabulary of one command level, for argument vectors that mostly make sense.
#[derive(Default)]
struct Level {
    /// (spelling, takes a value)
    options: Vec<(String, bool)>,
    positionals: usize,
    /// (spellings: name, aliases, `-c` short flags, `--x` long flags; the subcommand's level)
    subs: Vec<(Vec<String>, Level)>,
}

fn level(spec: &CmdSpec) -> Level {
    let mut l = Level::default();
    for op in &spec.ops {
        match op {
            CmdOp::Arg(a) => {
                let flag = a.ops.iter().rev().find_map(|o| if let ArgOp::Action(i) = o { Some(*i >= 2) } else { None }).unwrap_or(false);
                let mut named = false;
                for o in &a.ops {
                    match o {
                        ArgOp::Short(c) | ArgOp::ShortAlias(c) | ArgOp::VisibleShortAlias(c) => {
                            named = true;
                            l.options.push((format!("-{c}"), !flag));
                        }
                        ArgOp::Long(x) | ArgOp::Alias(x) | ArgOp::VisibleAlias(x) => {
                            named = true;
                            l.options.push((format!("--{x}"), !flag));
                        }
                        _ => {}
                    }
                }
                if !named {
                    l.positionals += 1;
                }
            }
            CmdOp::Subcommand(sub) => {
                let mut names = vec![sub.name.clone()];
                for o in &sub.ops {
                    match o {
                        CmdOp::Alias(x) | CmdOp::VisibleAlias(x) | CmdOp::Name(x) => names.push(x.clone()),
                        CmdOp::ShortFlag(c) | CmdOp::ShortFlagAlias(c) | CmdOp::VisibleShortFlagAlias(c) => names.push(format!("-{c}")),
                        CmdOp::LongFlag(x) | CmdOp::LongFlagAlias(x) | CmdOp::VisibleLongFlagAlias(x) => names.push(format!("--{x}")),
                        _ => {}
                    }
                }
                l.subs.push((names, level(sub)));
            }
            _ => {}
        }
    }
    l
}

fn walk(rng: &mut Rng, l: &Level, argv: &mut Vec<String>, noise: &Vocab) {
    let mut values_left = l.positionals;
    for _ in 0..rng.below(5) {
        let r = rng.below(20);
        if r < 13 && !l.options.is_empty() {
            let (opt, takes_value) = rng.pick(&l.options).clone();
            let value = rng.pick(VALUES).to_string();
            match (takes_value, rng.below(4)) {
                (false, 0) if opt.len() == 2 && l.options.len() > 1 => {
                    // stacked short flags: -ab
                    let other = &rng.pick(&l.options).0;
                    argv.push(format!("{opt}{}", other.strip_prefix('-').filter(|o| o.chars().count() == 1).unwrap_or("")));
                }
                (false, _) => argv.push(opt),
                (true, 0) => argv.push(if opt.starts_with("--") { format!("{opt}={value}") } else { format!("{opt}{value}") }),
                (true, 1) => argv.push(format!("{opt}={value}")),
                (true, 2) => {
                    argv.push(opt);
                    argv.push(value);
                    if rng.chance(30) {
                        argv.push(rng.pick(VALUES).to_string());
                    }
                }
                (true, _) => {
                    argv.push(opt);
                    argv.push(value);
                }
            }
        } else if r < 18 && (values_left > 0 || rng.chance(10)) {
            values_left = values_left.saturating_sub(1);
            argv.push(rng.pick(VALUES).to_string());
        } else if r == 18 {
            argv.push(rng.pick(&["-h", "--help", "-V", "--version", "--", "-", "help"]).to_string());
        } else if !noise.longs.is_empty() {
            argv.push(format!("--{}", rng.pick(&noise.longs)));
        }
    }
    if !l.subs.is_empty() && rng.chance(60) {
        let (names, sub) = rng.pick(&l.subs);
        argv.push(rng.pick(names).clone());
        walk(rng, sub, argv, noise);
    }
}

pub fn gen_argvs(rng: &mut Rng, spec: &CmdSpec, count: usize) -> Vec<Vec<String>> {
    let mut v = Vocab::default();
    collect(spec, &mut v);
    v.shorts.extend(['h', 'V', 'z']);
    v.longs.extend(["help", "version", "unknown"].map(String::from));
    v.subs.push("help".to_string());
    let top = level(spec);
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let mut argv = vec!["prog".to_string()];
        if i == 0 {
            out.push(argv);
            continue;
        }
        if rng.chance(85) {
            // mostly well-formed: options of the right level, with values where they take one
            walk(rng, &top, &mut argv, &v);
            out.push(argv);
            continue;
        }
        // tokens from anywhere in the command tree
        for _ in 0..rng.below(7) {
            let tok = match rng.below(14) {
                0 | 1 => format!("-{}", rng.pick(&v.shorts)),
                2 | 3 => format!("--{}", rng.pick(&v.longs)),
                4 => format!("--{}={}", rng.pick(&v.longs), rng.pick(VALUES)),
                5 => format!("-{}{}", rng.pick(&v.shorts), rng.pick(VALUES)),
                6 => format!("-{}{}", rng.pick(&v.shorts), rng.pick(&v.shorts)),
                7 => format!("-{}={}", rng.pick(&v.shorts), rng.pick(VALUES)),
                8 | 9 | 10 => rng.pick(VALUES).to_string(),
                11 | 12 => rng.pick(&v.subs).clone(),
                _ => rng.pick(&["--", "-", "--=", "-h", "--help", "-V", "help"]).to_string(),
            };
            argv.push(tok);
        }
        out.push(argv);
    }
    out
}
