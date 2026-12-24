#!/usr/bin/env python3
"""Compare the human-written gold spec with the verified (Claude-written) spec of the same crate.

For each function that both specs give a contract, the script generates Verus obligations from
the two specs and runs Verus on them in a scratch copy of the verified crate.

  Claude => gold  Does the verified contract give everything the gold contract asks for?
                  A wrapper with the gold contract calls the verified function, so Verus checks
                  gold_pre ==> claude_pre (at the call) and
                  gold_pre && claude_post ==> gold_post (the wrapper's ensures).
  gold => Claude  Does the gold contract give everything the verified contract promises?
                  A wrapper with Claude's contract calls a stand-in that has the gold contract.

Usage:  python3 compare_specs.py VERUS_FIXED HUMAN_SPEC [--proofs FILE] [--report FILE]
                                 [--features F ...] [--invariant NAME] [--verus-arg ARG ...] [--keep]
  VERUS_FIXED  the verified crate (its root, or a folder that contains it, such as verus_fixed/)
  HUMAN_SPEC   the gold spec: a crate's source tree (its root, or a folder that contains it, such
               as verus_human_written_spec/), or a single .rs file
  --proofs and --report default to spec_proofs.rs and spec_comparison.md next to this script.

Which contracts are compared. In both specs, a contract is the `requires`/`ensures` of an exec
function inside `verus!`: a free function, an inherent method, or a trait method. A trait
method's contract is the trait declaration's clauses (for traits the crate defines) plus the
impl's. Functions that `macro_rules!` macros generate are found by expanding each invocation, and
only items whose `cfg` holds are used (--features; the host's pointer width and byte order;
`verus_keep_ghost`).
Functions are matched by self type, trait and name; free functions by name. A function of the
verified crate that is outside `verus!` (or in a `#[verifier::external]` module) is trusted.

Conventions applied to the gold spec (each one is listed in the report):
  * gold definitions (spec fns, gold-only structs, ...) are copied into a module `gold_defs`, and
    gold contracts refer to them there, so they never mix with the verified crate's definitions of
    the same name; `closed` becomes `open`, since the comparison needs their bodies. A definition
    keeps its name, unless several gold modules define that name: then it is named after its
    module path (`a__b__name`);
  * a copied gold definition keeps the meaning of the names it took from its own module: that
    module's items, and what the module imports from the crate, become absolute paths (in
    `gold_defs`, `self::name`); a path to a gold item, qualified or through an alias or a
    re-export, is redirected the same way;
  * a gold free spec function that the verified crate defines identically (mode, generics,
    signature and body, up to the paths of the functions it calls, which must be the same
    functions in turn) is not copied: gold contracts mean the crate's function;
  * gold spec methods of an inherent impl (`impl T { spec fn m }`) are renamed `gold_m`, since a
    type's methods share one namespace, unless the verified crate defines `T::m` identically
    (mode, signature and body, in an impl of the same module, and calling only methods that are
    not renamed): then gold contracts mean the crate's `m`, as for same-named types and traits;
    a call `x.m(..)` whose receiver type is unknown is renamed if `m` is renamed on every type;
    in a copied method, `Self` in a parameter type is the impl's type, and `Self::X` that names
    no item of the type is the impl's trait's associated item;
  * when a copied gold definition (an inherent spec method or a view) reads private fields of a
    verified type, those fields are `pub(crate)` in the scratch copy of the verified crate;
  * in the scratch copy, the verified crate's `closed` spec functions are `open` (`open(crate)`
    where they were `pub`), so the obligations see their definitions, and the private functions
    compared and private lemmas (free, and of the compared types' inherent impls) are
    `pub(crate)`, so that proofs (--proofs) can call them. If that copy does not compile, the
    comparison uses one with only the fields opened, and the report says why;
  * external specifications (`external_trait_specification`, `external_type_specification`,
    `external_fn_specification`, `assume_specification`), in either spec, specify items outside
    the crate: they are neither compared nor copied;
  * gold `View` impls become a `GoldView` trait (`x@` -> `x.gv()`);
  * with --invariant NAME, `x@.valid()` on NAME's argument type is read as the gold function NAME;
  * the gold spec's `broadcast axiom`s are in force;
  * an obligation whose gold contract mentions capacity is also checked with capacity removed,
    so that "differs only in capacity" is reported separately;
  * an obligation whose generated code does not compile (e.g. the two signatures differ) is
    reported as such, with the compiler's message, and the others are checked without it.

Proofs go in a separate file (--proofs), with these markers:
  * `proof fn` / `spec fn` items: lemmas, placed in the generated module;
  * `// @hint <obligation> before|after` followed by one `proof { }` block: inserted into that
    obligation's wrapper before or after the call it checks (`<obligation>` may be a pattern with
    `*`, `?` or `[...]`; `*`: every obligation);
  * `// @hide <obligation> <spec fn path>`: that spec function's definition is hidden in the
    obligation's wrapper (it only takes facts away, to keep the solver's search small);
  * `// @note <obligation>` followed by comment lines: an explanation shown next to a failure
    (`<obligation>` may be a pattern with `*`, `?` or `[...]`; an obligation's own note comes
    first, then the first pattern that matches it);
  * `// @interpret <name>`: the gold `uninterp spec fn <name>` is replaced by the `spec fn <name>`
    that the proofs file defines (a modeling choice; the report prints it);
  * `// @call <obligation> <expression>`: that obligation's wrapper calls the function as
    <expression>, for when the two signatures differ (a modeling choice; the report prints it);
  * `// @type <gold path> <verified path>`: the gold spec's type (e.g. one of a dependency) is
    read as the verified crate's type (a modeling choice; the report prints it);
  * `// @view <verified type path>: <V> = <expr>`: in gold definitions and contracts, `x@` on that
    verified type, which has no gold `View`, is `<expr>` (over `self`) of type `<V>` (a modeling
    choice; the report prints it).
The obligations themselves are generated from the specs on every run, so proofs cannot change
what is proved; the proofs file may not contain assume, admit, external_body, axioms or other
trusted constructs.

Adaptations for clap_builder. The script comes from github.com/Shawn-Zhai/rngs (rand_chacha/
claude_human_spec_comparison, commit 7698233); that version is kept as compare_specs.upstream.py.
On this crate it compared nothing: it read contracts only inside `verus!`, and it called bare
`verus`, which cannot build a crate with dependencies. Changed here (`diff` the two files):
  * contracts are also read from Verus's attribute syntax: `#[verus_verify]` on an item or impl and
    `#[verus_spec(ret => requires .. ensures ..)]` on a function; `external`/`external_body`
    functions count as trusted;
  * a trait impl's contract that is given through vstd's `..SpecImpl` traits (`FromSpecImpl`,
    `PartialEqSpecImpl`, `IndexSpecImpl`, ...) is written out as an `ensures`;
  * functions are matched by self type, trait *with its arguments*, and name (`From<&str> for Id` and
    `From<Str> for Id` are different functions); impls for several types give one obligation each;
  * the scratch crate is checked with `cargo verus focus`, in a copy of its workspace; --features also
    switches the default features off, and `cfg`s are read with the features Cargo would enable;
  * the scratch copy opens private modules and types too (visibility only);
  * only the gold definitions that some compared contract reaches are copied. A gold ghost type that has
    the name of one of the crate's (both specs have an `ArgView`) is copied as a type of its own;
  * obligations are spread over 32 submodules, which Verus checks in parallel;
  * an ensures clause `ret@ == V { f: e, ..base }` is also stated field by field (an equivalent form
    that the solver handles in linear time);
  * more markers in the proofs file:
      `// @given <obligation>` + a condition: adds a second obligation `<obligation>__given` with that
        extra precondition. If it is proved while <obligation> is not, the report says `needs a
        precondition`: the verified contract gives the gold one wherever the condition holds. This is
        NOT a pass by itself: it needs a @note that says why the condition is right;
      `// @rlimit <obligation> <n>`: more solver resources (cannot change what is provable);
      an `@interpret` whose gold function is compiled out in a configuration is skipped there.

Exit status: 0 if every comparable obligation in the Claude => gold direction is proved (or
differs only in capacity, or has a note), 1 otherwise, 2 if the gold definitions or the proofs do
not compile or verify.
"""
import argparse
import collections
import fnmatch
import os
import re
import shutil
import struct
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
PTR_WIDTH = struct.calcsize('P') * 8
SHARDS = 32

# ------------------------------------------------------------------------------ tokens


TOKEN_RE = re.compile(r'''
    (?P<ws>\s+)
  | (?P<lcomment>//[^\n]*)
  | (?P<bcomment>/\*)
  | (?P<rawstr>b?r(?P<hashes>\#*)")
  | (?P<str>b?"(?:\\.|[^"\\])*")
  | (?P<char>b?'(?:\\(?:x[0-9a-fA-F]{2}|u\{[0-9a-fA-F]+\}|.)|[^'\\\n])')
  | (?P<lifetime>'[A-Za-z_]\w*)
  | (?P<num>\d[\w]*(?:\.\d[\w]*)?(?:[eE][+-]?\d+)?)
  | (?P<ident>r\#[A-Za-z_]\w*|[A-Za-z_]\w*)
  | (?P<punct><==>|==>|<==|=~~=|=~=|===|!==|&&&|\|\|\||::|->|=>|==|!=|<=|>=|&&|\|\||\+=|-=|\*=|/=|%=|\^=|&=|\|=|\.\.=|\.\.\.|\.\.|[^\s])
''', re.VERBOSE | re.DOTALL)
IDENT_RE = re.compile(r'[A-Za-z_]\w*$')


class Tok:
    __slots__ = ('t', 's', 'e')

    def __init__(self, t, s, e):
        self.t, self.s, self.e = t, s, e

    def __repr__(self):
        return self.t


def tokenize(text):
    """Tokens of Rust/Verus source, without whitespace and comments."""
    toks, i = [], 0
    while i < len(text):
        m = TOKEN_RE.match(text, i)
        kind = m.lastgroup
        if kind == 'bcomment':
            depth, j = 1, m.end()
            while depth:
                if text.startswith('/*', j):
                    depth, j = depth + 1, j + 2
                elif text.startswith('*/', j):
                    depth, j = depth - 1, j + 2
                else:
                    j += 1
            i = j
            continue
        if kind == 'rawstr':
            end = text.index('"' + m.group('hashes'), m.end()) + 1 + len(m.group('hashes'))
            toks.append(Tok(text[i:end], i, end))
            i = end
            continue
        if kind not in ('ws', 'lcomment', 'hashes'):
            toks.append(Tok(m.group(), i, m.end()))
        i = m.end()
    return toks


OPEN, CLOSE = '([{', ')]}'


def tt(x):
    return x.t if isinstance(x, Tok) else x


def match_close(toks, i):
    """Index of the bracket closing toks[i] (one of `([{`)."""
    depth = 0
    for j in range(i, len(toks)):
        t = tt(toks[j])
        if t in OPEN:
            depth += 1
        elif t in CLOSE:
            depth -= 1
            if depth == 0:
                return j
    raise ValueError('unbalanced brackets')


def match_angle(toks, i):
    """Index of the `>` closing the `<` at toks[i] (in generics; `->` is one token)."""
    depth = 0
    for j in range(i, len(toks)):
        t = tt(toks[j])
        if t == '<':
            depth += 1
        elif t == '>':
            depth -= 1
            if depth == 0:
                return j
    raise ValueError('unbalanced generics')


def text_of(src, toks, a, b):
    """Source text of toks[a..=b]."""
    return src[toks[a].s:toks[b].e]


def line_indent(src, offset):
    start = src.rfind('\n', 0, offset) + 1
    return len(src[start:offset]) - len(src[start:offset].lstrip(' ')), src[start:offset].strip() == ''


def strs(toks):
    """Token strings of Toks, with two `<` (or two `>`) that touch in the source glued back into
    `<<` (`>>`). The tokenizer keeps them apart, for generics; glued, they also read as shifts,
    and Rust splits them again in generics."""
    out = []
    for k, t in enumerate(toks):
        if out and t.t in ('<', '>') and out[-1] == t.t and toks[k - 1].e == t.s:
            out[-1] += t.t
        else:
            out.append(t.t)
    return out


def retok(s):
    return strs(tokenize(s))

# ------------------------------------------------------------------------------- items

ITEM_KINDS = {'fn', 'struct', 'enum', 'union', 'trait', 'impl', 'mod', 'use', 'type', 'const',
              'static', 'extern', 'macro_rules', 'broadcast_use', 'broadcast_group',
              'assume_specification'}
MODIFIERS = {'pub', 'const', 'unsafe', 'async', 'open', 'closed', 'spec', 'proof', 'exec',
             'uninterp', 'broadcast', 'axiom', 'tracked', 'ghost', 'default'}
SPEC_MODS = {'spec', 'proof', 'uninterp', 'axiom', 'open', 'closed'}
CLAUSE_KWS = {'requires', 'ensures', 'recommends', 'decreases', 'opens_invariants', 'no_unwind',
              'returns', 'invariant'}


class Item:
    def __init__(self, **kw):
        self.__dict__.update(kw)


def parse_items(src, toks, lo, hi):
    """Items in toks[lo:hi]: kind, token span, modifiers, body span and (for impls and traits)
    members. A macro invocation `name!(..)` is an item of kind `macro_call`."""
    items, i = [], lo
    while i < hi:
        start = i
        while i < hi and toks[i].t == '#':
            j = i + 1 + (toks[i + 1].t == '!')
            i = match_close(toks, j) + 1
        if i >= hi:
            break
        if toks[i].t == ';':
            i += 1
            continue
        mods, vis = [], None
        if toks[i].t == 'pub':
            vis = i
            i += 1
            if toks[i].t == '(':
                i = match_close(toks, i) + 1
        while toks[i].t in MODIFIERS:
            if toks[i].t == 'const' and toks[i + 1].t not in ('fn', 'unsafe', 'extern'):
                break
            if toks[i].t == 'broadcast' and toks[i + 1].t in ('use', 'group'):
                break
            mods.append(toks[i].t)
            i += 1
            if mods[-1] in ('open', 'closed') and toks[i].t == '(':  # `open(crate) spec fn`
                i = match_close(toks, i) + 1
        if toks[i].t == 'extern' and toks[i + 1].t.startswith('"'):
            i += 2
        kw = i
        kind = toks[i].t
        if kind == 'broadcast':
            kind = 'broadcast_' + toks[i + 1].t
        mn = macro_name_at(toks, i, hi) if kind not in ITEM_KINDS else None
        if mn is not None:  # `kw` is the macro's name (after a path, if any)
            kw = mn
            end = match_close(toks, mn + 2)
            if end + 1 < hi and toks[end + 1].t == ';':
                end += 1
            items.append(Item(kind='macro_call', start=start, kw=kw, vis=vis, mods=mods, body=None,
                              members=[], end=end))
            i = end + 1
            continue
        if kind not in ITEM_KINDS:
            raise ValueError(f'unexpected token {kind!r} at offset {toks[i].s}')
        item = Item(kind=kind, start=start, kw=kw, vis=vis, mods=mods, body=None, members=[])
        if kind == 'fn':
            indent, _ = line_indent(src, toks[start].s)
            k, saw_clause = kw + 2, False  # (after the name: a function may be called `requires`)
            while True:
                t = toks[k].t
                if t == '{':
                    col, alone = line_indent(src, toks[k].s)
                    if not saw_clause or (alone and col == indent):
                        item.body = (k, match_close(toks, k))
                        item.end = item.body[1]
                        break
                    k = match_close(toks, k) + 1
                    continue
                if t in '([':
                    k = match_close(toks, k) + 1
                    continue
                if t == ';':
                    item.end = k
                    break
                if t in CLAUSE_KWS and toks[k - 1].t != '.':
                    saw_clause = True
                k += 1
        elif kind in ('impl', 'trait', 'struct', 'enum', 'union', 'mod', 'broadcast_group'):
            k = kw + 1
            while toks[k].t not in ('{', ';'):
                k = match_close(toks, k) + 1 if toks[k].t in '([' else k + 1
            if toks[k].t == ';':
                item.end = k
            else:
                item.body = (k, match_close(toks, k))
                item.end = item.body[1]
                if kind in ('impl', 'trait'):
                    item.members = parse_items(src, toks, k + 1, item.body[1])
        elif kind == 'macro_rules':
            item.end = match_close(toks, kw + 3)
        elif kind in ('const', 'static'):  # `exec static X: T ensures .. { .. }` has no `=` or `;`
            k, saw_eq = kw, False
            while True:
                t = toks[k].t
                if t == ';':
                    break
                if t == '=':
                    saw_eq = True
                if t == '{' and not saw_eq:
                    k = match_close(toks, k)
                    break
                k = match_close(toks, k) + 1 if t in OPEN else k + 1
            item.end = k
        else:  # use, type, extern crate, broadcast use, ...
            k = kw
            while toks[k].t != ';':
                k = match_close(toks, k) + 1 if toks[k].t in OPEN else k + 1
            item.end = k
        items.append(item)
        i = item.end + 1
    return items


def macro_name_at(toks, i, hi):
    """Index of the macro name if toks[i..] starts a macro invocation `m!(..)` or a path-qualified
    one `a::b::m!(..)`, else None."""
    n = i
    while n + 2 < hi and toks[n + 1].t == '::' and IDENT_RE.match(toks[n + 2].t):
        n += 2
    if IDENT_RE.match(toks[n].t) and n + 2 < hi and toks[n + 1].t == '!' and toks[n + 2].t in OPEN:
        return n
    return None


def vis_of(toks, i):
    """Visibility of an item whose `pub` (if any) is toks[i]: `pub`, `pub(crate)`, `pub(super)`,
    `pub(incrate)` (tokens joined), or '' (private)."""
    if i is None or toks[i].t != 'pub':
        return ''
    if toks[i + 1].t == '(':
        return ''.join(t.t for t in toks[i:match_close(toks, i + 1) + 1])
    return 'pub'


# items that specify something outside the crate (std, ...): they are neither compared nor copied
EXTERNAL_SPEC = re.compile(r'verifier\s*::\s*external_(?:trait|type|fn)_specification')


def attr_spans(toks, a, b):
    """The `#[..]` / `#![..]` attributes in toks[a:b], as (start, end) index pairs."""
    spans, i = [], a
    while i < b:
        if toks[i].t == '#':
            j = i + 1 + (toks[i + 1].t == '!')
            e = match_close(toks, j)
            spans.append((i, e))
            i = e + 1
        else:
            i += 1
    return spans

# ------------------------------------------------------------------------------- cfg


def split_commas(ts):
    parts, cur, depth = [], [], 0
    for t in ts:
        if t in OPEN:
            depth += 1
        elif t in CLOSE:
            depth -= 1
        if t == ',' and depth == 0:
            parts.append(cur)
            cur = []
        else:
            cur.append(t)
    if cur:
        parts.append(cur)
    return parts


def eval_cfg(ts, features):
    """Value of a cfg predicate (token strings): all/any/not, `feature = ".."`,
    `target_pointer_width = ".."` and `target_endian = ".."` (the host's), and `verus_keep_ghost`
    (true). Others: false."""
    if not ts:
        return True
    name = ts[0]
    if len(ts) > 1 and ts[1] == '(':
        args = [eval_cfg(p, features) for p in split_commas(ts[2:match_close(ts, 1)])]
        return {'all': all(args), 'any': any(args), 'not': not args[0] if args else True}.get(name, False)
    if len(ts) > 2 and ts[1] == '=':
        value = ts[2].strip('"')
        if name == 'feature':
            return value in features
        if name == 'target_pointer_width':
            return value == str(PTR_WIDTH)
        if name == 'target_endian':
            return value == sys.byteorder
        return False
    return name == 'verus_keep_ghost'


def cfg_holds(toks, spans, features):
    for a, e in spans:
        j = a + 1 + (toks[a + 1].t == '!')
        if toks[j + 1].t == 'cfg' and toks[j + 2].t == '(':
            if not eval_cfg([t.t for t in toks[j + 3:match_close(toks, j + 2)]], features):
                return False
    return True

# --------------------------------------------------------------------------- signatures


# tokens after which a `|` opens the parameters of a closure or quantifier (else it is a bitwise or)
BINDER_BEFORE = {None, 'forall', 'exists', 'choose', 'move', '(', '[', '{', ',', '=', '!', '=>', '==>',
                 '<==', '<==>', '&&', '||', '&&&', '|||', 'return', ':'}


def split_top(toks, lo, hi, angle=False):
    """Split toks[lo:hi] at top-level commas (not inside brackets, generics or `|..|` binders)."""
    parts, cur, depth, adepth, binder, prev = [], [], 0, 0, False, None
    for t in toks[lo:hi]:
        s = t.t
        if s in OPEN:
            depth += 1
        elif s in CLOSE:
            depth -= 1
        elif angle and s == '<':
            adepth += 1
        elif angle and s == '>':
            adepth -= 1
        elif s == '|' and depth == 0 and (binder or prev in BINDER_BEFORE):
            binder = not binder  # `|x, y|` of a closure or quantifier (not a bitwise `|`)
        prev = s
        if s == ',' and depth == 0 and adepth == 0 and not binder:
            parts.append(cur)
            cur = []
        else:
            cur.append(t)
    if cur:
        parts.append(cur)
    return parts


class Sig:
    pass


def parse_sig(src, toks, item):
    """Name, generics, receiver, params, return, where and clauses of a fn item."""
    sg = Sig()
    k = item.kw + 1
    sg.name = toks[k].t
    k += 1
    sg.generics = ''
    if toks[k].t == '<':
        e = match_angle(toks, k)
        sg.generics = text_of(src, toks, k + 1, e - 1)
        k = e + 1
    pe = match_close(toks, k)
    params = split_top(toks, k + 1, pe, angle=True)
    sg.receiver, sg.recv_lt, sg.params = None, '', []
    for p in params:
        ts = [t.t for t in p]
        if 'self' in ts and ':' not in ts:
            sg.recv_lt = ts[1] if len(ts) > 1 and ts[0] == '&' and ts[1].startswith("'") else ''
            sg.receiver = '&mut' if ts[:2] == ['&', 'mut'] or (len(ts) > 2 and ts[0] == '&' and ts[2] == 'mut') \
                else '&' if ts[0] == '&' else 'self'
            continue
        colon = ts.index(':')
        pname = ''.join(ts[:colon]).replace('mut', '') if ts[0] == 'mut' else ''.join(ts[:colon])
        if pname == '_':
            pname = f'unnamed{len(sg.params)}'
        sg.params.append((pname, text_of(src, p, colon + 1, len(p) - 1)))
    k = pe + 1
    sg.ret_name = sg.ret_type = None
    end = item.body[0] if item.body else item.end
    if toks[k].t == '->':
        k += 1
        if toks[k].t == '(' and toks[k + 1].t not in ('(', ')') and toks[k + 2].t == ':':
            e = match_close(toks, k)
            sg.ret_name = toks[k + 1].t
            sg.ret_type = text_of(src, toks, k + 3, e - 1)
            k = e + 1
        else:
            a, depth = k, 0
            while k < end and not (depth == 0 and toks[k].t in CLAUSE_KWS | {'where'}):
                depth += toks[k].t == '<'
                depth -= toks[k].t == '>'
                k = match_close(toks, k) + 1 if toks[k].t in '([' else k + 1
            sg.ret_type = text_of(src, toks, a, k - 1)
    sg.where = ''
    if toks[k].t == 'where':
        a = k + 1
        while k < end and not (toks[k].t in CLAUSE_KWS and toks[k - 1].t != '.'):
            k = match_close(toks, k) + 1 if toks[k].t in '([' else k + 1
        sg.where = text_of(src, toks, a, k - 1).rstrip(',')
    sg.clauses = {}
    is_kw = lambda k: toks[k].t in CLAUSE_KWS and toks[k - 1].t != '.'  # not `f.requires(..)`
    while k < end:
        if is_kw(k):
            kwd, a = toks[k].t, k + 1
            k += 1
            while k < end and not is_kw(k):
                k = match_close(toks, k) + 1 if toks[k].t in OPEN else k + 1
            sg.clauses[kwd] = [c for c in split_top(toks, a, k) if c]
        else:
            k += 1
    return sg


def verus_attr(toks, a, b):
    """How the attributes in toks[a:b] ask Verus to treat an item outside `verus!`: 'verify'
    (`#[verus_verify]`, `#[verus_spec(..)]`), 'external' (`#[verifier::external]`,
    `#[verus_verify(external)]`) or None."""
    how = None
    for s, e in attr_spans(toks, a, b):
        ts = [t.t for t in toks[s:e + 1]]
        if ts[2:5] == ['verifier', '::', 'external'] or ts[2:5] == ['verus_verify', '(', 'external']:
            return 'external'
        if ts[2] in ('verus_verify', 'verus_spec'):
            how = 'verify'
    return how


def attribute_clauses(toks, item, sig):
    """Add to `sig` the contract in the item's `#[verus_spec(ret => requires .. ensures ..)]`."""
    for s, e in attr_spans(toks, item.start, item.kw):
        if toks[s + 2].t != 'verus_spec' or toks[s + 3].t != '(':
            continue
        k, end = s + 4, match_close(toks, s + 3)
        if k + 1 < end and toks[k + 1].t == '=>':
            sig.ret_name = toks[k].t
            k += 2
        is_kw = lambda j: toks[j].t in CLAUSE_KWS and toks[j - 1].t not in ('.', '::')
        while k < end:
            if not is_kw(k):
                raise SystemExit(f'`verus_spec` attribute not understood at token {toks[k].t!r} of {sig.name}')
            kwd, a = toks[k].t, k + 1
            k += 1
            while k < end and not is_kw(k):
                k = match_close(toks, k) + 1 if toks[k].t in OPEN else k + 1
            sig.clauses[kwd] = [c for c in split_top(toks, a, k) if c]


def impl_parts(src, toks, item):
    """(generics text, trait text or None, self type text) of an impl item."""
    k = item.kw + 1
    gen = ''
    if toks[k].t == '<':
        e = match_angle(toks, k)
        gen = text_of(src, toks, k + 1, e - 1)
        k = e + 1
    head_end = item.body[0]
    w = next((j for j in range(k, head_end) if toks[j].t == 'where'), head_end)
    f = None
    depth = 0
    for j in range(k, w):
        depth += toks[j].t == '<'
        depth -= toks[j].t == '>'
        if toks[j].t == 'for' and depth == 0:
            f = j
    if f is None:
        return gen, None, text_of(src, toks, k, w - 1)
    return gen, text_of(src, toks, k, f - 1), text_of(src, toks, f + 1, w - 1)


def impl_where(src, toks, item):
    """The `where` clause of an impl item's header (without `where`), or ''."""
    head_end = item.body[0]
    w = next((j for j in range(item.kw + 1, head_end) if toks[j].t == 'where'), None)
    return text_of(src, toks, w + 1, head_end - 1).rstrip(',') if w is not None and w + 1 < head_end else ''


def core_type(ty):
    """`&'a mut crate::Slab<T>` -> ('&mut', 'Slab')."""
    ts = [t.t for t in tokenize(ty or '')]
    prefix = ''
    while ts and ts[0] in ('&', 'mut') or (ts and ts[0].startswith("'")):
        if ts[0] == '&':
            prefix += '&'
        elif ts[0] == 'mut':
            prefix += 'mut '
        ts = ts[1:]
    name = ''
    depth = 0
    for t in ts:
        if t == '<':
            depth += 1
        elif t == '>':
            depth -= 1
        elif depth == 0 and IDENT_RE.match(t):
            name = t
    return prefix.strip(), name


SPEC_TRAITS = {'From': 'vstd::std_specs::convert::FromSpec', 'PartialEq': 'vstd::std_specs::cmp::PartialEqSpec',
               'PartialOrd': 'vstd::std_specs::cmp::PartialOrdSpec', 'Ord': 'vstd::std_specs::cmp::OrdSpec',
               'Borrow': 'vstd::std_specs::borrow::BorrowSpec', 'BitOr': 'vstd::std_specs::ops::BitOrSpec',
               'Index': 'vstd::std_specs::core::IndexSpec', 'RangeBounds': 'vstd::std_specs::range::RangeBoundsSpec'}


def fn_key(self_ty, trait, name):
    """(self type, trait, name). A trait impl's arguments are part of the key (`From<ref_str>`), so
    that `From<&str> for Id` and `From<Str> for Id` are different functions."""
    pre, base = core_type(self_ty)
    tr = core_type(trait)[1] if trait else ''
    if trait:
        ts = tokenize(trait + ' ; ' + (self_ty or ''))
        words = []  # `&`, and the last segment of each path (std's `ffi::OsStr` is not clap's `OsStr`)
        for k, t in enumerate(ts):
            if t.t == '&':
                words.append('ref')
            elif IDENT_RE.match(t.t) and not (k + 1 < len(ts) and ts[k + 1].t == '::'):
                words.append(('ffi_' if k > 1 and ts[k - 2].t == 'ffi' else '') + t.t)
                if t.t == base and tr != base and k > 1 and ts[k - 1].t == '::' and ';' in [x.t for x in ts[k:]]:
                    words[-1] = f'{ts[k - 2].t}_{t.t}'  # `From<io::Error> for Error<F>`
        args = '_'.join(w for w in words if w not in (tr, base, 'Self'))
        tr += f'<{args}>' if args else ''
    return ((pre + ' ' if pre else '') + base, tr, name)

# ------------------------------------------------------------------------- macro_rules


def bind(pattern, args, text):
    """Bind the metavariables of a `macro_rules!` arm's pattern (token strings) to the text of an
    invocation's arguments (Toks into `text`). None if the arm does not match. Handles `$x:frag`
    and literal tokens; repetitions `$(...)*` are not supported."""
    elems, i = [], 0
    while i < len(pattern):
        if pattern[i] == '$' and i + 3 < len(pattern) and pattern[i + 2] == ':':
            elems.append(('var', pattern[i + 1], pattern[i + 3]))
            i += 4
        else:
            elems.append(('lit', pattern[i]))
            i += 1
    out, j = {}, 0
    for n, e in enumerate(elems):
        if e[0] == 'lit':
            if j >= len(args) or args[j].t != e[1]:
                return None
            j += 1
        elif e[2] in ('ident', 'literal', 'lifetime', 'tt'):
            if j >= len(args):
                return None
            out[e[1]] = text[args[j].s:args[j].e]
            j += 1
        else:  # ty, expr, path, pat, ...: everything up to the next literal token of the pattern
            stop = next((x[1] for x in elems[n + 1:] if x[0] == 'lit'), None)
            start, depth = j, 0
            while j < len(args) and not (depth == 0 and args[j].t == stop):
                depth += (args[j].t in OPEN) - (args[j].t in CLOSE)
                j += 1
            if j == start:
                return None
            out[e[1]] = text[args[start].s:args[j - 1].e]
    return out if j == len(args) else None

# ----------------------------------------------------------------------- reading a spec


class Doc:
    """A piece of source: a file, or the body of a macro invocation with its arguments in."""

    def __init__(self, label, text, mp):
        self.label, self.text, self.mp, self.toks = label, text, mp, tokenize(text)


def crate_files(root):
    """{module path: (relative path, text)} of a crate source tree, or of a single file."""
    if os.path.isfile(root):
        return {(): (os.path.basename(root), open(root).read())}
    src = os.path.join(root, 'src')
    out = {}
    for dirpath, _, names in os.walk(src):
        for n in sorted(names):
            if not n.endswith('.rs'):
                continue
            path = os.path.join(dirpath, n)
            parts = os.path.relpath(path, src)[:-3].split(os.sep)
            if parts in (['lib'], ['main']):
                mp = ()
            elif parts[-1] == 'mod':
                mp = tuple(parts[:-1])
            else:
                mp = tuple(parts)
            out[mp] = (os.path.relpath(path, root), open(path).read())
    return out


class Source:
    """The items of a crate (or a gold spec file) that the comparison needs."""

    def __init__(self, root, features, is_gold=False):
        self.is_gold = is_gold
        self.features = features
        self.fns = collections.defaultdict(list)  # key -> [function record] (verified, with contract or not)
        self.unmatched_impls, self.si_done = [], set()
        self.trusted_at = set()                   # (key, module) of those that are methods
        self.trusted = set()                      # keys of functions outside `verus!`
        self.traits = {}                          # trait name -> record
        self.defs = []                            # spec-level items (copied for the gold side)
        self.inherent_spec = set()                # (type, method) of spec methods of inherent impls
        self.inherent_bodies = collections.defaultdict(list)  # (type, method) -> [(module of the impl, mode, signature and body tokens)]
        self.views, self.model_fields = {}, {}
        self.mod_items = collections.defaultdict(set)
        self.imports = collections.defaultdict(list)
        self.field_types, self.structs, self.names = {}, set(), set()
        self.trusted_types, self.plain_structs = set(), []
        self.declared_types = set()               # types given an `external_type_specification`
        self.uninterp, self.axioms, self.axiom_covered = set(), [], set()
        self.external_mods, self.warnings, self.macros = set(), [], {}
        self.uninterp_text = set()                # names of the uninterpreted functions of every configuration
        self.off_mods = set()                     # modules (files) whose `cfg` does not hold
        self.mod_vis, self.item_vis = {}, {}      # module path -> visibility; (module path, name) -> visibility
        self.spec_impls = []                      # impls of vstd's `..SpecImpl` traits (contracts of trait methods)
        self.external_specs = []                  # external specifications (neither compared nor copied)
        files = crate_files(root)
        docs = []
        for mp, (rel, text) in sorted(files.items(), key=lambda kv: (len(kv[0]), kv[0])):
            self.uninterp_text |= set(re.findall(r'\buninterp\s+spec\s+fn\s+(\w+)', text))
            toks = tokenize(text)
            blank = list(text)
            for k in range(len(toks) - 3):
                if toks[k].t != 'macro_rules' or toks[k + 1].t != '!' or toks[k + 3].t not in OPEN:
                    continue
                arms, a = [], k + 4
                close = match_close(toks, k + 3)
                while a < close and toks[a].t in OPEN:
                    p_close = match_close(toks, a)
                    b_open = p_close + 2  # after `=>`
                    b_close = match_close(toks, b_open)
                    arms.append(([t.t for t in toks[a + 1:p_close]], toks[b_open].e, toks[b_close].s))
                    a = b_close + 1 + (b_close + 1 < close and toks[b_close + 1].t == ';')
                self.macros[toks[k + 2].t] = (text, arms, rel)
                for _, lo, hi in arms:  # bodies are read only through their invocations
                    for x in range(lo, hi):
                        if blank[x] != '\n':
                            blank[x] = ' '
            docs.append(Doc(rel, ''.join(blank), mp))
        for d in docs:
            if any(d.mp[:len(e)] == e for e in self.off_mods):
                continue  # in a module whose `cfg` does not hold
            ext = any(d.mp[:len(e)] == e for e in self.external_mods)
            self.walk(d, 0, len(d.toks), d.mp, ext)
        # which viewed types are placeholders: their view uses an uninterpreted function no axiom covers
        self.placeholder_types = set()

    def cfg_ok(self, doc, a, b):
        return cfg_holds(doc.toks, attr_spans(doc.toks, a, b), self.features)

    def walk(self, doc, lo, hi, mp, ext, depth=0):
        """Items outside `verus!`: modules, imports, macro invocations; `verus!` blocks are read
        with `collect`."""
        toks, i = doc.toks, lo
        while i < hi:
            a0 = i
            while i < hi and toks[i].t == '#':
                i = match_close(toks, i + 1 + (toks[i + 1].t == '!')) + 1
            if i >= hi:
                break
            t = toks[i].t
            if t == ';':
                i += 1
                continue
            if t == 'verus' and i + 2 < hi and toks[i + 1].t == '!' and toks[i + 2].t == '{':
                c = match_close(toks, i + 2)
                self.collect(doc, i + 3, c, mp, ext, depth)
                i = c + 1
                continue
            j = i
            if toks[j].t == 'pub':
                j += 1
                if toks[j].t == '(':
                    j = match_close(toks, j) + 1
            kw = toks[j].t
            ok = self.cfg_ok(doc, a0, i)
            if kw == 'mod' and ok:
                self.mod_vis[mp + (toks[j + 1].t,)] = vis_of(toks, i)
            if kw == 'mod' and toks[j + 2].t == '{':
                c = match_close(toks, j + 2)
                if ok:
                    self.mod_items[mp].add(toks[j + 1].t)
                    self.walk(doc, j + 3, c, mp + (toks[j + 1].t,), ext, depth)
                i = c + 1
                continue
            if kw == 'mod':
                if ok:
                    self.mod_items[mp].add(toks[j + 1].t)
                    if re.search(r'verifier\s*::\s*external\s*[\],)]', doc.text[toks[a0].s:toks[i].s]):
                        self.external_mods.add(mp + (toks[j + 1].t,))
                else:
                    self.off_mods.add(mp + (toks[j + 1].t,))
                i = j + 3
                continue
            if kw == 'use':
                e = j
                while toks[e].t != ';':
                    e = match_close(toks, e) + 1 if toks[e].t in OPEN else e + 1
                if ok:
                    self.imports[mp].append((doc, j, e))
                i = e + 1
                continue
            if kw == 'macro_rules':
                i = match_close(toks, j + 3) + 1
                continue
            mn = macro_name_at(toks, j, hi)
            if mn is not None:
                c = match_close(toks, mn + 2)
                if ok:
                    self.expand(doc, mn, c, mp, ext, False, depth)
                i = c + 1
                continue
            # any other item outside `verus!` is not verified
            k = j
            while k < hi:
                if toks[k].t == ';':
                    break
                if toks[k].t == '{':
                    k = match_close(toks, k)
                    break
                k = match_close(toks, k) + 1 if toks[k].t in '([' else k + 1
            if ok:
                try:
                    for it in parse_items(doc.text, toks, a0, min(k, hi - 1) + 1):
                        if verus_attr(toks, it.start, it.kw) and not ext:
                            self.attribute_item(doc, it, mp, ext, depth)
                        else:
                            self.unverified(doc, it, mp)
                except (ValueError, IndexError):
                    pass
            i = k + 1

    def attribute_item(self, doc, it, mp, ext, depth):
        """An item outside `verus!` that Verus verifies through its attribute syntax
        (`#[verus_verify]` / `#[verus_spec(..)]`): read like an item inside `verus!`, with each
        function's contract taken from its `#[verus_spec(..)]`. In a `#[verus_verify]` impl every
        method is verified, unless it is marked external."""
        toks = doc.toks
        if it.kind == 'fn':
            self.add_fn(doc, it, mp, ext, None, None, '', '')
            self.names.add(toks[it.kw + 1].t)
            self.mod_items[mp].add(toks[it.kw + 1].t)
            self.item_vis[(mp, toks[it.kw + 1].t)] = vis_of(toks, it.vis)
            return
        if it.kind == 'impl':
            gen, trait, self_ty = impl_parts(doc.text, toks, it)
            where = impl_where(doc.text, toks, it)
            for m in it.members:
                if m.kind == 'fn' and self.cfg_ok(doc, m.start, m.kw):
                    if verus_attr(toks, m.start, m.kw) == 'external':
                        self.trusted.add(fn_key(self_ty, trait, toks[m.kw + 1].t))
                    else:
                        self.add_fn(doc, m, mp, ext, self_ty, trait, gen, where)
            return
        self.item(doc, it, mp, ext, depth)

    def unverified(self, doc, it, mp):
        toks = doc.toks
        if it.kind in ('struct', 'enum', 'union'):
            self.trusted_types.add(toks[it.kw + 1].t)
            self.plain_structs.append(Item(doc=doc, it=it, mp=mp, kind=it.kind))
            self.structs.add(toks[it.kw + 1].t)
        if it.kind not in ('impl', 'use', 'macro_call', 'macro_rules', 'broadcast_use', 'assume_specification'):
            self.names.add(toks[it.kw + 1].t)
            self.mod_items[mp].add(toks[it.kw + 1].t)
            self.item_vis[(mp, toks[it.kw + 1].t)] = vis_of(toks, it.vis)
        if it.kind == 'fn':
            self.trusted.add(('', '', toks[it.kw + 1].t))
        if it.kind == 'impl':
            gen, trait, self_ty = impl_parts(doc.text, toks, it)
            for m in it.members:
                if m.kind == 'fn':
                    self.trusted.add(fn_key(self_ty, trait, toks[m.kw + 1].t))
                    self.trusted_at.add((fn_key(self_ty, trait, toks[m.kw + 1].t), mp))

    def expand(self, doc, j, c, mp, ext, in_verus, depth):
        name = doc.toks[j].t
        if name not in self.macros or depth > 8:
            return
        mtext, arms, _ = self.macros[name]
        args = doc.toks[j + 3:c]
        for arm, (pattern, lo, hi) in enumerate(arms):
            b = bind(pattern, args, doc.text)
            if b is None:
                continue
            body = re.sub(r'\$(\w+)', lambda m: b.get(m.group(1), m.group(0)).replace('\n', ' '), mtext[lo:hi])
            sub = Doc(f'{doc.label}: {name}!({doc.text[args[0].s:args[-1].e] if args else ""})', body, mp)
            sub.origin = (name, arm, b)  # (to find an item of the expansion in the macro's definition)
            if in_verus:
                self.collect(sub, 0, len(sub.toks), mp, ext, depth + 1)
            else:
                self.walk(sub, 0, len(sub.toks), mp, ext, depth + 1)
            return
        self.warnings.append(f'{doc.label}: no arm of `{name}!` matches its arguments')

    def collect(self, doc, lo, hi, mp, ext, depth=0):
        """Items inside a `verus!` block."""
        try:
            items = parse_items(doc.text, doc.toks, lo, hi)
        except (ValueError, IndexError) as e:
            self.warnings.append(f'{doc.label}: a `verus!` block could not be read ({e}); skipped')
            return
        for it in items:
            self.item(doc, it, mp, ext, depth)

    def item(self, doc, it, mp, ext, depth):
        toks = doc.toks
        if not self.cfg_ok(doc, it.start, it.kw):
            return
        kind = it.kind
        if kind == 'macro_call':
            close = match_close(toks, it.kw + 2)
            if toks[it.kw].t == 'verus':  # a `verus!` block inside verified code (from a macro)
                self.collect(doc, it.kw + 3, close, mp, ext, depth)
            else:
                self.expand(doc, it.kw, close, mp, ext, True, depth)
            return
        if kind == 'use':
            self.imports[mp].append((doc, it.kw, it.end))
            return
        if kind == 'assume_specification' or EXTERNAL_SPEC.search(doc.text[toks[it.start].s:toks[it.kw].s]):
            self.declared_types |= {core_type(m)[1] for m in re.findall(
                r'struct\s+\w+(?:<[^(]*>)?\s*\((.*?)\)\s*(?:;|where)', doc.text[toks[it.kw].s:toks[it.end].e], re.S)}
            self.external_specs.append(' '.join(doc.text[toks[it.kw].s:toks[it.end].e].split())[:80])
            return
        if kind in ('impl', 'broadcast_use', 'macro_rules'):
            name = None
        else:
            name = toks[it.kw + 1 + (kind == 'broadcast_group')].t
            self.names.add(name)
            self.mod_items[mp].add(name)
            self.item_vis[(mp, name)] = vis_of(toks, it.vis)
        if kind == 'mod':
            self.mod_vis[mp + (name,)] = vis_of(toks, it.vis)
            if it.body:
                self.collect(doc, it.body[0] + 1, it.body[1], mp + (name,), ext, depth)
            return
        if kind == 'fn':
            if set(it.mods) & SPEC_MODS:
                if 'uninterp' in it.mods:
                    self.uninterp.add(name)
                if 'axiom' in it.mods and 'broadcast' in it.mods:
                    self.axioms.append(name)
                    for j in range(it.kw, it.end):
                        if toks[j].t == '#' and toks[j + 2].t == 'trigger':
                            self.axiom_covered.add(toks[j + 4].t)
                self.defs.append(Item(doc=doc, it=it, mp=mp, kind='fn'))
            else:
                self.add_fn(doc, it, mp, ext, None, None, '', '')
            return
        if kind in ('struct', 'enum', 'union'):
            self.structs.add(name)
            if kind == 'struct' and it.body:
                for f in split_top(toks, it.body[0] + 1, it.body[1], angle=True):
                    ts = [t.t for t in f]
                    if ':' in ts:
                        self.field_types[(name, ts[ts.index(':') - 1])] = core_type(
                            text_of(doc.text, f, ts.index(':') + 1, len(f) - 1))[1]
            self.defs.append(Item(doc=doc, it=it, mp=mp, kind=kind))
            return
        if kind == 'trait':
            rec = Item(name=name, mp=mp, doc=doc, it=it, assoc=set(), methods={}, vis=vis_of(toks, it.vis))
            for m in it.members:
                if m.kind in ('type', 'const', 'fn'):
                    rec.assoc.add(toks[m.kw + 1].t)
                if m.kind == 'fn' and not set(m.mods) & SPEC_MODS:
                    msig = parse_sig(doc.text, toks, m)
                    attribute_clauses(toks, m, msig)
                    rec.methods[toks[m.kw + 1].t] = Item(doc=doc, it=m, sig=msig, mp=mp)
            self.traits[name] = rec
            self.defs.append(Item(doc=doc, it=it, mp=mp, kind='trait'))
            return
        if kind == 'impl':
            gen, trait, self_ty = impl_parts(doc.text, toks, it)
            tcore = core_type(trait)[1] if trait else None
            if tcore == 'View':
                self.views[core_type(self_ty)[1]] = Item(doc=doc, it=it)
                self.defs.append(Item(doc=doc, it=it, mp=mp, kind='view'))
                return
            if tcore and tcore.endswith('SpecImpl'):
                self.spec_impls.append(Item(doc=doc, it=it, mp=mp, trait=trait, self_ty=self_ty, gen=gen,
                                            where=impl_where(doc.text, toks, it)))
                return
            # (gold proof functions are claims without a proof, their bodies are `assert(false)`: not copied)
            spec_members = [m for m in it.members if m.kind == 'fn' and set(m.mods) & SPEC_MODS
                            and not (self.is_gold and 'proof' in m.mods)]
            if not trait and spec_members:
                for m in spec_members:
                    self.inherent_spec.add((core_type(self_ty)[1], toks[m.kw + 1].t))
                    self.inherent_bodies[(core_type(self_ty)[1], toks[m.kw + 1].t)].append((mp, tuple(
                        [x for x in m.mods if x in ('spec', 'proof')] + strs(toks[m.kw:m.end + 1]))))
                self.defs.append(Item(doc=doc, it=it, mp=mp, kind='inherent', members=spec_members,
                                      self_ty=self_ty, gen=gen))
            where = impl_where(doc.text, toks, it)
            for m in it.members:
                if m.kind == 'fn' and not set(m.mods) & SPEC_MODS and self.cfg_ok(doc, m.start, m.kw):
                    self.add_fn(doc, m, mp, ext, self_ty, trait, gen, where)
            return
        if kind in ('const', 'static', 'type', 'broadcast_group'):
            self.defs.append(Item(doc=doc, it=it, mp=mp, kind=kind))

    def add_fn(self, doc, m, mp, ext, self_ty, trait, gen, impl_where_):
        sig = parse_sig(doc.text, doc.toks, m)
        attribute_clauses(doc.toks, m, sig)
        key = fn_key(self_ty, trait, sig.name) if self_ty else ('', '', sig.name)
        if ext:
            self.trusted.add(key)
            return
        attrs = doc.text[doc.toks[m.start].s:doc.toks[m.kw].s]
        self.fns[key].append(Item(key=key, doc=doc, it=m, sig=sig, mp=mp, self_ty=self_ty, trait=trait,
                                  gen=gen, impl_where=impl_where_, unsafe='unsafe' in m.mods,
                                  external_body=bool(re.search(r'(?:verifier\s*::\s*|verus_verify\s*\(\s*)external_body', attrs))))

    def finish(self):
        """Placeholders and model fields, once every item is known."""
        self.placeholder_types = set()
        for name, v in self.views.items():
            used = {v.doc.toks[j].t for j in range(v.it.start, v.it.end)} & self.uninterp
            if used - self.axiom_covered:
                self.placeholder_types.add(name)
        structs = {d.doc.toks[d.it.kw + 1].t: d for d in self.defs if d.kind == 'struct' and d.it.body}
        for name, v in self.views.items():
            toks = v.doc.toks
            j = next((j for j in range(v.it.start, v.it.end) if toks[j].t == 'type' and toks[j + 1].t == 'V'), None)
            st = structs.get(toks[j + 3].t) if j is not None else None
            if st:
                lo, hi = st.it.body
                st_toks = st.doc.toks
                self.model_fields[name] = []
                for f in split_top(st_toks, lo + 1, hi, angle=True):  # (fields whose `cfg` holds)
                    a = next((x for x, t in enumerate(f) if t.t == ':' and f[x - 1].t != ':'), None)
                    if a and cfg_holds(f + f[-1:] * 4, attr_spans(f, 0, a), self.features):
                        self.model_fields[name].append(f[a - 1].t)

    def add_spec_impls(self, copy):
        """Contracts that vstd's trait specifications give through `impl FromSpecImpl<T> for U` and
        the like: `obeys_from_spec() ==> ret == from_spec(v)`, `index_req` as a precondition, .. They
        are added to the exec method's contract. With `copy` (the gold side) the spec methods become
        free spec functions of the same body, since the verified crate has its own impl of the trait;
        otherwise the clause names the trait's own spec methods."""
        for si in self.spec_impls:
            toks = si.doc.toks
            tname = core_type(si.trait)[1]
            base = tname[:-len('SpecImpl')]
            ttoks = retok(si.trait)
            args = ttoks[ttoks.index('<'):] if '<' in ttoks else []
            methods = {toks[m.kw + 1].t: m for m in si.it.members if m.kind == 'fn'}
            obeys = next((n for n in methods if n.startswith('obeys_')), None)
            st = retok(si.self_ty)
            for n, m in methods.items():
                f = re.fullmatch(r'(?:(\w+)_(spec|req)|spec_(\w+))', n)
                if n == obeys or not f:
                    continue
                exec_name = f.group(1) or f.group(3)
                key = fn_key(si.self_ty, base + ''.join(a if not IDENT_RE.match(a) else ' ' + a for a in args), exec_name)
                recs = self.fns.get(key, [])
                if len(recs) != 1:
                    self.unmatched_impls.append(f'{fn_label(key)} ({len(recs)} verified functions)')
                    continue
                rec = recs[0]
                call_args = (['self'] if rec.sig.receiver else []) + [a for a, _ in rec.sig.params]
                if n == 'index_req':
                    call_args = ['self', '&' + call_args[1]]

                def ref(meth):  # a path to the spec method
                    if not copy:
                        path = SPEC_TRAITS.get(base)
                        return ['<', *st, 'as', *retok(path), *args, '>', '::', meth] if path else None
                    gens = [g[1] if g[0] == 'const' else g[0] for g in split_commas(retok(si.gen)) if not g[0].startswith("'")]
                    return [names[meth]] + (['::', '<'] + ','.join(gens).replace(',', ' , ').split() + ['>'] if gens else [])
                names = {x: 'si_' + re.sub(r'\W', '_', '_'.join(key[:2])) + '_' + x for x in (n, obeys) if x}
                if copy:
                    for x in names:
                        mm = methods[x]
                        sg = parse_sig(si.doc.text, toks, mm)
                        body = strs(toks[mm.body[0]:mm.body[1] + 1])
                        if (core_type(si.self_ty)[1], names[x]) not in self.si_done:
                            self.si_done.add((core_type(si.self_ty)[1], names[x]))
                            ps = ([f"slf_: {'&' if sg.receiver == '&' else ''}{si.self_ty}"] if sg.receiver else []) + \
                                [f'{a}: {t}' for a, t in sg.params]
                            sub = lambda ts: ' '.join(
                                'slf_' if t == 'self' else (
                                    (f'<{si.self_ty}>' if ts[k + 1:k + 2] == ['::'] and '<' in si.self_ty else si.self_ty)
                                    if t == 'Self' else t) for k, t in enumerate(ts))
                            text = (f"pub open spec fn {names[x]}{'<' + si.gen + '>' if si.gen else ''}"
                                    f"({sub(retok(', '.join(ps)))}) -> {sub(retok(sg.ret_type))}"
                                    f"{' where ' + si.where if si.where else ''}\n{sub(body)}\n")
                            doc = Doc(si.doc.label + ': (spec impl)', text, si.mp)
                            it = parse_items(text, doc.toks, 0, len(doc.toks))[0]
                            self.defs.append(Item(doc=doc, it=it, mp=si.mp, kind='fn'))
                            self.names.add(names[x])
                            self.mod_items[si.mp].add(names[x])
                if ref(n) is None:
                    self.unmatched_impls.append(f'{fn_label(key)} (trait {base})')
                    continue
                call = ref(n) + ['('] + ' , '.join(call_args).replace('&', '& ').split() + [')']
                shown = f'{tname}::{n}: ' + ' '.join(si.doc.text[toks[m.body[0]].s:toks[m.body[1]].e].split())
                if f.group(2) == 'req':
                    rec.impl_req = getattr(rec, 'impl_req', []) + [(call, shown, si.mp, {})]
                else:
                    guard = ref(obeys) + ['(', ')', '==>'] if obeys else []
                    rec.impl_ens = getattr(rec, 'impl_ens', []) + [
                        (guard + [rec.sig.ret_name or 'ret', '=='] + call, shown, si.mp, {})]

    def visible_at_root(self, mp, name=None):
        """Whether the module `crate::<mp>` (and, given `name`, its item `name`) can be named from a
        module at the crate root, such as the generated `gold_check`. Unknown visibility (an item
        that a macro or a re-export provides) counts as visible."""
        def ok(vis, decl_mp):  # an item declared in module `decl_mp`
            return (not decl_mp or vis in ('pub', 'pub(crate)', 'pub(incrate)')
                    or (vis == 'pub(super)' and len(decl_mp) == 1))
        for i in range(1, len(mp)):
            v = self.mod_vis.get(mp[:i + 1])
            if v is not None and not ok(v, mp[:i]):
                return False
        v = self.item_vis.get((mp, name)) if name is not None else None
        return v is None or ok(v, mp)

    def path_visible(self, segs):
        """`visible_at_root` for an absolute path (`crate`, then module and item names)."""
        segs = tuple(segs[1:]) if segs and segs[0] == 'crate' else tuple(segs)
        if not segs or segs in self.mod_vis:
            return self.visible_at_root(segs)
        return self.visible_at_root(segs[:-1], segs[-1])

    def trait_path(self, name):
        rec = self.traits.get(name)
        return '::'.join(('crate',) + rec.mp + (name,)) if rec else None

    def contract(self, rec):
        """(requires, ensures) of a function record: the trait declaration's clauses (traits of
        this crate), renamed to the impl's parameters, then the function's own. Each clause is
        (tokens, original text, module path, renames)."""
        req, ens = [], []
        tdecl = self.traits.get(core_type(rec.trait)[1]).methods.get(rec.sig.name) \
            if rec.trait and core_type(rec.trait)[1] in self.traits else None
        orig = lambda doc, c: ' '.join(doc.text[c[0].s:c[-1].e].split())
        if tdecl:
            ren = {a: b for (a, _), (b, _) in zip(tdecl.sig.params, rec.sig.params) if a != b}
            if tdecl.sig.ret_name and tdecl.sig.ret_name != (rec.sig.ret_name or 'ret'):
                ren[tdecl.sig.ret_name] = rec.sig.ret_name or 'ret'  # (`side_sig` names it `ret`)
            for c in tdecl.sig.clauses.get('requires', []):
                req.append((strs(c), orig(tdecl.doc, c), tdecl.mp, ren))
            for c in tdecl.sig.clauses.get('ensures', []):
                ens.append((strs(c), orig(tdecl.doc, c), tdecl.mp, ren))
        req += getattr(rec, 'impl_req', [])
        ens += getattr(rec, 'impl_ens', [])
        for c in rec.sig.clauses.get('requires', []):
            req.append((strs(c), orig(rec.doc, c), rec.mp, {}))
        for c in rec.sig.clauses.get('ensures', []):
            ens.append((strs(c), orig(rec.doc, c), rec.mp, {}))
        return req, ens

# ---------------------------------------------------------------------------- imports


def flatten_use(doc, a, b, mp, mod_items):
    """Import lines (`use path;`, `use path as x;`, `use path::*;`) of the `use` item at
    toks[a..b], with paths made absolute (`crate::..`)."""
    ts = [t.t for t in doc.toks[a + 1:b]]

    def walk(ts, prefix):
        out, k, path = [], 0, list(prefix)
        while k < len(ts):
            t = ts[k]
            if t == '::':
                k += 1
            elif t == '{':
                e = match_close(ts, k)
                for part in split_commas(ts[k + 1:e]):
                    out += walk(part, path)
                return out
            elif t == '*':
                out.append((path, None, True))
                return out
            elif t == 'as':
                out.append((path, ts[k + 1], False))
                return out
            else:
                path.append(t)
                k += 1
        if path:
            if path[-1] == 'self':
                path = path[:-1]
            out.append((path, None, False))
        return out

    lines = []
    for path, alias, glob in walk(ts, []):
        if not path:
            continue
        if path[0] == 'self':
            path = ['crate', *mp, *path[1:]]
        elif path[0] == 'super':
            up = list(mp)
            while path and path[0] == 'super':
                up, path = up[:-1], path[1:]
            path = ['crate', *up, *path]
        elif path[0] != 'crate' and path[0] in mod_items.get(mp, ()):
            path = ['crate', *mp, *path]
        p = '::'.join(path)
        name = alias or ('*' if glob else path[-1])
        lines.append((name, f'use {p}::*;' if glob else (f'use {p} as {alias};' if alias else f'use {p};'),
                      path[0], path))
    return lines


def import_block(src, mps, local_only=False):
    """The import lines of the modules `mps` of `src`, one per imported name."""
    seen, out = set(), []
    for mp in mps:  # (a `..SpecImpl` trait has the methods of its `..Spec`: never both, or calls are ambiguous)
        uses = [u for doc, a, b in src.imports.get(mp, []) for u in flatten_use(doc, a, b, mp, src.mod_items)]
        whole = {name: path for name, _, root, path in uses if name != '*' and len(path) > 1}
        for name, line, root, path in uses:
            if len(path) == 1 and root in whole:  # `use A as B;` of a name the module imports
                path = whole[root]
                root, line = path[0], f"use {'::'.join(path)} as {name};"
            if local_only and root in ('crate', 'self', 'super'):
                continue
            if path[-1] in src.macros and (len(path) == 1 or root in ('crate', 'self', 'super')):
                continue  # a re-export of the crate's own `macro_rules!` (expanded by this script)
            if root == 'crate' and not src.path_visible(path):
                continue  # private to its module: the generated module cannot import it
            key = line if name == '*' else name
            if local_only and name.endswith('SpecImpl'):
                continue
            if key not in seen:
                seen.add(key)
                out.append(line)
    return out

# ---------------------------------------------------------------------------- rewriting


def expr_before(ts, i):
    """Start index of the postfix expression that ends at ts[i-1] (e.g. `old(self)`, `self.slab`)."""
    j = i - 1
    while j >= 0:
        if ts[j] == ')':
            depth = 0
            while True:
                depth += ts[j] == ')'
                depth -= ts[j] == '('
                if depth == 0:
                    break
                j -= 1
            if j > 0 and IDENT_RE.match(ts[j - 1]):
                j -= 1
        if j > 1 and ts[j - 1] == '.':
            j -= 2
            continue
        if j > 0 and ts[j - 1] == '*':
            j -= 1
        return j
    return 0


def expr_type(ts, a, b, env, field_types):
    """Core type of ts[a:b] (`slf`, `old(slf)`, `final(slf)`, `slf.slab`, a param, ...), or None."""
    e = [t for t in ts[a:b] if t not in ('*', '(', ')', 'old', 'final')]
    if not e or e[0] not in env:
        return None
    ty = env[e[0]]
    for k in range(1, len(e) - 1, 2):
        if e[k] != '.':
            return None
        ty = field_types.get((ty, e[k + 1]))
        if ty is None:
            return None
    return ty


def expr_after(ts, i):
    """End index (exclusive) of the operand of a binary `==` that starts at ts[i]."""
    stop = {',', ';', '&&', '||', '&&&', '|||', '==>', '<==>', '<==', '=>', '==', '!=', '===', '!=='}
    depth, j = 0, i
    while j < len(ts):
        t = ts[j]
        if t in OPEN:
            depth += 1
        elif t in CLOSE:
            if depth == 0:
                break
            depth -= 1
        elif depth == 0 and t in stop:
            break
        j += 1
    return j


def binders(ts):
    """Names bound inside a clause: closure/quantifier parameters `|x: T, y|` and `let x`."""
    out, k = set(), 0
    while k < len(ts):
        if ts[k] == '|' and (k == 0 or ts[k - 1] in ('forall', 'exists', 'choose', '(', ',', '=', '!')):
            e = next((x for x in range(k + 1, len(ts)) if ts[x] == '|'), k)
            for x in range(k + 1, e):
                if IDENT_RE.match(ts[x]) and (x + 1 >= e or ts[x + 1] in (':', ',')) \
                        and ts[x - 1] in ('|', ',', '(', 'mut'):  # (not the type of `|s: T|`)
                    out.add(ts[x])
            k = e + 1
            continue
        if ts[k] == 'let' and k + 1 < len(ts) and IDENT_RE.match(ts[k + 1]):
            out.add(ts[k + 1])
        k += 1
    return out


class Ctx:
    """How to rewrite clauses and types of one function, on one side (gold or Claude)."""

    def __init__(self, **kw):
        self.__dict__.update(kw)


def gold_lookup(gold, mp, name, path=False):
    """The name in `gold_defs` of the gold definition `name` that module `mp` refers to (with
    `path`: by a path whose module is `mp`), or None. A definition is found in its own module; a
    name that only one gold module defines is also found from other modules (imports, re-exports),
    unless `mp` has a gold item of that name that is not copied."""
    dn = getattr(gold, 'def_name', {}) if gold is not None else {}
    if (mp, name) in dn:
        return dn[(mp, name)]
    if name in gold.mod_items.get(mp, ()) and not path:
        return None
    if path and name in gold.mod_items.get(mp, ()):
        return None
    return getattr(gold, 'unique', {}).get(name)


def map_type_paths(ts, types):
    """Token strings `ts` with each gold type path of `types` ((gold path, verified path), from
    `@type`) replaced by the verified path. A gold import of the path is mapped the same way."""
    for gp, vp in types:
        g, v = retok(gp), retok(vp)
        out, k = [], 0
        while k < len(ts):
            if ts[k:k + len(g)] == g and (k == 0 or ts[k - 1] != '::') and \
                    (k + len(g) >= len(ts) or ts[k + len(g)] != '::'):
                out += v
                k += len(g)
            else:
                out.append(ts[k])
                k += 1
        ts = out
    return ts


def path_end(ts, k):
    """Index of the last identifier of the path that starts at ts[k] (`a::b::c`)."""
    j = k
    while j + 2 < len(ts) and ts[j + 1] == '::' and IDENT_RE.match(ts[j + 2]):
        j += 2
    return j


def import_scope(src, mp):
    """{name: absolute path} of what module `mp` imports, also through `use super::*`."""
    cache = src.__dict__.setdefault('import_cache', {})
    if mp not in cache:
        cache[mp] = {}
        lines = [x for doc, a, b in src.imports.get(mp, []) for x in flatten_use(doc, a, b, mp, src.mod_items)]
        named = {n: path for n, _, root, path in lines
                 if n != '*' and (root == 'crate' or n not in ('str', 'char', 'usize', 'u8'))}  # (`std::str`: the module)
        for n, _, root, path in lines:
            if n == '*' and root == 'crate' and tuple(path[1:]) != tuple(mp):
                m = tuple(path[1:])
                cache[mp].update(import_scope(src, m))
                cache[mp].update({x: [*path, x] for x in src.mod_items.get(m, ())})
        cache[mp].update(named)
    return cache[mp]


def rewrite(ts, cx, renames=None, locals_=()):
    """Clause (or type) tokens -> tokens that mean the same in the generated module:
    the receiver is `slf`, `Self` is the self type (`Self::X` -> `<T as Trait>::X`), module-relative
    names are made absolute, and on the gold side gold definitions are `gold_defs::..`."""
    renames = renames or {}
    gold_side = cx.side == 'gold'
    if gold_side and getattr(cx, 'gold', None) is not None and getattr(cx.gold, 'types', None):
        ts = map_type_paths(list(ts), cx.gold.types)
    local = set(locals_) | binders(ts) | set(renames.values())
    out, k = [], 0
    while k < len(ts):
        t = ts[k]
        prev = out[-1] if out else ''
        nxt = ts[k + 1] if k + 1 < len(ts) else ''
        if t in ('crate', 'super', 'self') and nxt == '::' and prev not in ('.', '::'):
            segs, j = [t], k
            while j + 2 < len(ts) and ts[j + 1] == '::' and IDENT_RE.match(ts[j + 2]):
                segs.append(ts[j + 2])
                j += 2
            up, rest = list(cx.mp), segs
            if rest[0] == 'self':
                rest = rest[1:]
            elif rest[0] == 'crate':
                up, rest = [], rest[1:]
            else:
                while rest and rest[0] == 'super':
                    up, rest = up[:-1], rest[1:]
            fin = gold_lookup(cx.gold, tuple(up + rest[:-1]), rest[-1], path=True) \
                if gold_side and rest and getattr(cx, 'gold', None) is not None else None
            tail = []
            if not fin and gold_side and len(rest) > 1 and getattr(cx, 'gold', None) is not None:  # `module::Enum::Variant`
                fin = gold_lookup(cx.gold, tuple(up + rest[:-2]), rest[-2], path=True)
                tail = ['::', rest[-1]] if fin else []
            if fin:
                out += (retok(fin) if fin.startswith('crate::') else ['gold_defs', '::', fin]) + tail
            else:
                out += retok('::'.join(['crate'] + up + rest))
            k = j + 1
            continue
        if (gold_side and getattr(cx, 'gold', None) is not None and nxt == '::' and prev not in ('.', '::')
                and t not in local and t in cx.src.mod_items.get(cx.mp, ())):
            j = path_end(ts, k)  # `submodule::..::x` relative to the clause's module
            segs = [ts[x] for x in range(k, j + 1, 2)]
            fin = gold_lookup(cx.gold, tuple(cx.mp) + tuple(segs[:-1]), segs[-1], path=True)
            if fin:
                out += retok(fin) if fin.startswith('crate::') else ['gold_defs', '::', fin]
                k = j + 1
                continue
        if t == 'self' and nxt != '::':
            out.append('slf')
        elif t == 'Self':
            if nxt == '::' and k + 2 < len(ts) and cx.self_ty:
                x = ts[k + 2]
                tp = next((cx.verified.trait_path(tr) for tr in cx.self_traits
                           if tr in cx.verified.traits and x in cx.verified.traits[tr].assoc), None) \
                    or (None if (core_type(cx.self_ty)[1], x) in cx.src.inherent_bodies
                        else getattr(cx, 'own_trait', None))  # (a trait of another crate: the impl's own)
                out += retok(f'<{cx.self_ty} as {tp}>') if tp else retok(f'<{cx.self_ty}>')
            else:
                out += retok(cx.self_ty) if cx.self_ty else ['Self']
        elif t in renames and prev not in ('.', '::'):
            out.append(renames[t])
        elif IDENT_RE.match(t) and prev not in ('.', '::', 'is') and nxt != '!' and t not in local:  # (`x is Variant`)
            fin = gold_lookup(cx.gold, tuple(cx.mp or ()), t) \
                if gold_side and getattr(cx, 'gold', None) is not None \
                and (nxt != '::' or (tuple(cx.mp or ()), t) in getattr(cx.gold, 'def_name', {})) else None  # (`Enum::Variant`)
            if fin:
                out += retok(fin) if fin.startswith('crate::') else ['gold_defs', '::', fin]
            elif cx.mp and t in cx.src.mod_items.get(cx.mp, ()):
                out += retok('::'.join(('crate',) + cx.mp + (t,)))
            elif cx.mp and t in import_scope(cx.src, cx.mp):  # imported by the clause's module
                path = import_scope(cx.src, cx.mp)[t]
                fin = gold_lookup(cx.gold, tuple(path[1:-1]), path[-1], path=True) \
                    if gold_side and getattr(cx, 'gold', None) is not None else None
                out += (retok(fin) if fin.startswith('crate::') else ['gold_defs', '::', fin]) if fin \
                    else retok('::'.join(path))
            else:
                out.append(t)
        else:
            out.append(t)
        k += 1
    return out


def assoc_type(ts, k):
    """The type `T` (its last path segment) of an associated path `T::m` or `<T>::m`, `::` at ts[k]."""
    j = k - 1
    if ts[j] == '>':
        depth = 0
        while j >= 0:
            depth += ts[j].count('>') if ts[j] != '->' else 0
            depth -= ts[j].count('<')
            if depth == 0:
                break
            j -= 1
        inner = ts[j + 1:k - 1]
        if 'as' in inner:
            return None
        return core_type(' '.join(inner))[1] if inner and ts[j - 1] not in ('::',) and not IDENT_RE.match(ts[j - 1]) \
            else ts[j - 1]
    return ts[j] if IDENT_RE.match(ts[j]) else None


def struct_update(ts):
    """({f: e}, base) if the tokens are `V { f: e, .., ..base }` (in any parentheses), else ({}, None).
    Comparing with `e` or `base.f` instead of with `(V { .. }).f` means the same; it keeps the
    clause linear in the number of fields."""
    while len(ts) > 2 and ts[0] == '(' and matching(ts, 0) == len(ts) - 1:
        ts = ts[1:-1]
    k = 0
    while k < len(ts) and (ts[k] == '::' or re.fullmatch(r'\w+', ts[k])):
        k += 1
    if k == 0 or k >= len(ts) or ts[k] != '{' or matching(ts, k) != len(ts) - 1:
        return {}, None
    parts, depth, cur = [], 0, []
    for t in ts[k + 1:-1]:
        depth += (t in ('(', '[', '{')) - (t in (')', ']', '}'))
        if t == ',' and depth == 0:
            parts.append(cur)
            cur = []
        else:
            cur.append(t)
    parts += [cur] if cur else []
    if not parts or parts[-1][0] != '..':
        return {}, None
    given = {}
    for part in parts[:-1]:
        if not re.fullmatch(r'\w+', part[0]) or (len(part) > 1 and part[1] != ':'):
            return {}, None
        given[part[0]] = part[2:] if len(part) > 1 else [part[0]]
    return given, parts[-1][1:]


def matching(ts, i):
    """Index of the bracket that closes `ts[i]`, or -1."""
    depth = 0
    for k in range(i, len(ts)):
        depth += (ts[k] in ('(', '[', '{')) - (ts[k] in (')', ']', '}'))
        if depth == 0:
            return k
    return -1


def rewrite_contract(ts, cx, env, renames, nocap=False):
    """A contract clause in the generated module: `rewrite`, then (gold side) the view, invariant
    and renamed-method conventions."""
    ts = rewrite(ts, cx, renames, env.keys())
    if cx.side != 'gold':
        return ts
    gold, field_types = cx.gold, cx.verified.field_types
    # A model equality `x@ == y` is compared field by field (the same meaning, and each field then
    # gets Verus's automatic extensional equality); the capacity-free variant drops `capacity`.
    k = 0
    while k < len(ts):
        if ts[k] in ('==', '===') and k > 0 and ts[k - 1] == '@':
            a = expr_before(ts, k - 1)
            ty = expr_type(ts, a, k - 1, env, field_types)
            if ty in gold.model_fields and ty not in gold.placeholder_types:
                b = expr_after(ts, k + 1)
                x, y = ts[a:k - 1], ts[k + 1:b]
                new = ['(']
                given, base = struct_update(y)
                for f in gold.model_fields[ty]:
                    if not (nocap and f == 'capacity'):
                        new += (['&&'] if len(new) > 1 else []) + x + ['@', '.', f, '==', '(']
                        if base is None:
                            new += y + [')', '.', f]
                        elif f in given:
                            new += given[f] + [')']
                        else:
                            new += base + [')', '.', f]
                new.append(')')
                ts = ts[:a] + new + ts[b:]
                k = a + len(new)
                continue
        k += 1
    out, k = [], 0
    while k < len(ts):  # x@.valid() -> x.gold_inv(); x@ -> x.gv(); x.m(..) -> x.gold_m(..)
        if ts[k] == '@':
            ty = expr_type(ts, expr_before(ts, k), k, env, field_types)
            if cx.inv_type and ty == cx.inv_type and ts[k + 1:k + 5] == ['.', 'valid', '(', ')']:
                out += ['.', 'gold_inv', '(', ')']
                k += 5
                continue
            if ty is None or ty in gold.views or ty in getattr(gold, 'extra_views', {}):
                out += ['.', 'gv', '(', ')']
                k += 1
                continue
        if ts[k] == '::' and 0 < k < len(ts) - 2 and ts[k + 2] in ('(', '::') and \
                (assoc_type(ts, k), ts[k + 1]) in gold.inherent_spec:  # `T::m(..)`
            out += ['::', 'gold_' + ts[k + 1]]
            k += 2
            continue
        if ts[k] == '.' and k + 2 < len(ts) and (ts[k + 2] == '(' or ts[k + 2:k + 4] == ['::', '<']):
            ty = expr_type(ts, expr_before(ts, k), k, env, field_types)
            if (ty, ts[k + 1]) in gold.inherent_spec or (ty is None and ts[k + 1] in gold.renamed_everywhere):
                out += ['.', 'gold_' + ts[k + 1]]
                k += 2
                continue
        out.append(ts[k])
        k += 1
    return out


def rewrite_def_text(d, cx, gold):
    """Source of a gold definition for the module `gold_defs`: `pub(crate)` visibility, `open`
    for `closed`, `View` -> `GoldView`, `x@` -> `x.gv()` for viewed types, and the renamed
    inherent spec methods."""
    src, toks, item = d.doc.text, d.doc.toks, d.it
    edits = []
    env_by_fn = []
    field_types = cx.verified.field_types

    inherent = item.kind == 'impl' and not impl_parts(src, toks, item)[1]
    dropped = set()  # members of an inherent impl that are not copied (the crate's same method, or not spec)
    if inherent:
        dself = core_type(impl_parts(src, toks, item)[2])[1]
        for m in item.members:
            if not (m.kind == 'fn' and set(m.mods) & SPEC_MODS) or 'proof' in m.mods or \
                    (dself, toks[m.kw + 1].t) in getattr(gold, 'same_methods', ()):
                dropped.add(m.start)

    def visit(it, top):
        if it.vis is not None and toks[it.vis + 1].t != '(':
            edits.append((it.vis, it.vis, 'pub(crate)'))
        elif it.vis is not None:
            edits.append((it.vis, match_close(toks, it.vis + 1), 'pub(crate)'))
        elif (top or inherent) and it.kind not in ('impl', 'broadcast_use'):
            edits.append((it.kw if not it.mods else next(j for j in range(it.start, it.kw + 1)
                                                         if toks[j].t == it.mods[0]), None, 'pub(crate) '))
        for j in range(it.start, it.kw):
            if toks[j].t == 'closed' and toks[j + 1].t in ('spec', 'fn'):
                edits.append((j, j, 'open'))
        if it.kind == 'fn':
            sg = parse_sig(src, toks, it)
            env = {n: core_type(t)[1] for n, t in sg.params}
            env_by_fn.append((it.start, it.end, env))
        for m in it.members:
            if m.start not in dropped:
                visit(m, False)
    visit(item, True)
    impl_self = None
    if item.kind == 'impl':
        _, trait, self_ty = impl_parts(src, toks, item)
        impl_self = core_type(self_ty)[1]
        if trait and core_type(trait)[1] == 'View':
            j = next(j for j in range(item.kw, item.body[0]) if toks[j].t == 'View')
            edits.append((j, j, 'GoldView'))
            for j in range(item.body[0], item.end):
                if toks[j].t == 'view' and toks[j - 1].t == 'fn':
                    edits.append((j, j, 'gv'))
        else:  # an inherent impl: only its spec methods, renamed (those the crate has too: dropped)
            for m in item.members:
                if m.kind == 'fn' and set(m.mods) & SPEC_MODS and 'proof' not in m.mods:
                    if (impl_self, toks[m.kw + 1].t) in getattr(gold, 'same_methods', ()):
                        edits.append((m.start, m.end, ''))
                    elif (impl_self, toks[m.kw + 1].t) not in gold.own_methods:
                        edits.append((m.kw + 1, m.kw + 1, 'gold_' + toks[m.kw + 1].t))
            for m in item.members:
                if not (m.kind == 'fn' and set(m.mods) & SPEC_MODS) or 'proof' in m.mods:
                    edits.append((m.start, m.end, ''))
    names = [t.t for t in toks]
    # A gold definition moves to `gold_defs`: the names it took from its own module (that module's
    # items, and what the module imports from the crate) become absolute paths, as `rewrite` does
    # for contract clauses; names and paths that refer to copied gold definitions become their
    # names in `gold_defs`. Names it declares itself (parameters, fields, binders) stay.
    dn = gold.def_name
    if item.kind in ('fn', 'const', 'static', 'type', 'struct', 'enum', 'union', 'trait', 'broadcast_group'):
        k = item.kw + 1 + (item.kind == 'broadcast_group')
        if dn.get((d.mp, names[k]), names[k]) != names[k]:
            edits.append((k, k, dn[(d.mp, names[k])]))
    scope, bare = {}, {}  # name -> absolute path; name -> its name in `gold_defs`
    for n in gold.mod_items.get(d.mp, ()):
        if (d.mp, n) in dn:
            bare[n] = dn[(d.mp, n)]
        else:
            scope[n] = ('crate',) + d.mp + (n,)
    for doc, a, b in gold.imports.get(d.mp, []):
        for n, _, root, path in flatten_use(doc, a, b, d.mp, gold.mod_items):
            if root != 'crate' or n == '*':
                continue
            fin = gold_lookup(gold, tuple(path[1:-1]), path[-1], path=True)
            if fin:
                bare[n] = fin
            else:
                scope[n] = tuple(path)
    declared = binders(names[item.start:item.end + 1]) | {
        names[j] for j in range(item.start, item.end) if names[j + 1] == ':'}
    decl_kws = {'fn', 'struct', 'enum', 'union', 'trait', 'type', 'const', 'static', 'mod', 'let'}
    covered = set()
    for j in range(item.start, item.end + 1):  # paths to copied gold definitions
        t = names[j]
        if names[j - 1] in ('.', '::') or j + 1 > item.end or names[j + 1] != '::' or t in declared:
            continue
        if t in ('crate', 'self', 'super'):
            base = {'crate': ('crate',), 'self': ('crate',) + d.mp}.get(t)
            if base is None:
                up = list(d.mp)
                k = j
                while names[k] == 'super' and k + 2 <= item.end and names[k + 1] == '::':
                    up, k = up[:-1], k + 2
                start, base = k, ('crate',) + tuple(up)
            else:
                start = j + 2
        elif t in scope:
            start, base = j + 2, scope[t]
        else:
            continue
        if start > item.end or not IDENT_RE.match(names[start]):
            continue
        e = path_end(names[:item.end + 1], start)
        segs = base + tuple(names[x] for x in range(start, e + 1, 2))
        fin = gold_lookup(gold, tuple(segs[1:-1]), segs[-1], path=True)
        if fin:  # (the definition is itself in `gold_defs`, unless it is the crate's)
            edits.append((j, e, fin if fin.startswith('crate::') else 'self::' + fin))
            covered.update(range(j, e + 1))
    for j in range(item.start, item.end + 1):
        t = names[j]
        if j in covered or t in declared or names[j - 1] in {'.', '::'} | decl_kws:
            continue
        if t in scope and (j + 1 > item.end or names[j + 1] not in ('!', ':')):
            edits.append((j, j, '::'.join(scope[t])))
        elif t in bare and bare[t] != t and (j + 1 > item.end or names[j + 1] not in ('!', ':', '::')):
            edits.append((j, j, bare[t]))
    for j in range(item.start, item.end + 1):
        env = {}
        for s, e, en in env_by_fn:
            if s <= j <= e:
                env = dict(en)
        if impl_self:
            env = {n: impl_self if t == 'Self' else t for n, t in env.items()}  # `other: &Self`
            env['self'] = impl_self
        if toks[j].t == '@' and (expr_type(names, expr_before(names, j), j, env, field_types) is None
                                 or expr_type(names, expr_before(names, j), j, env, field_types) in gold.views
                                 or expr_type(names, expr_before(names, j), j, env, field_types)
                                 in getattr(gold, 'extra_views', {})):
            edits.append((j, j, '.gv()'))
        if toks[j].t == '::' and j + 2 <= item.end and toks[j + 2].t in ('(', '::'):
            aty = assoc_type(names, j)
            if ((impl_self if aty == 'Self' else aty), toks[j + 1].t) in gold.inherent_spec:
                edits.append((j + 1, j + 1, 'gold_' + toks[j + 1].t))
        if toks[j].t == '.' and j + 2 <= item.end and toks[j + 2].t == '(' and (
                (expr_type(names, expr_before(names, j), j, env, field_types), toks[j + 1].t) in gold.inherent_spec
                or (expr_type(names, expr_before(names, j), j, env, field_types) is None
                    and toks[j + 1].t in gold.renamed_everywhere)):
            edits.append((j + 1, j + 1, 'gold_' + toks[j + 1].t))
    out, pos = [], toks[item.start].s
    for a, b, rep in sorted(edits, key=lambda e: (e[0], e[1] is None)):
        if b is None:  # insertion before toks[a]
            if toks[a].s < pos:
                continue
            out.append(src[pos:toks[a].s])
            out.append(rep)
            pos = toks[a].s
            continue
        if toks[a].s < pos:
            continue
        out.append(src[pos:toks[a].s])
        out.append(rep)
        pos = toks[b].e
    out.append(src[pos:toks[item.end].e])
    # doc comments become plain comments: those of removed members would document nothing
    return re.sub(r'^(\s*)//[/!]', r'\1//', ''.join(out), flags=re.M)

# -------------------------------------------------------------------------- generation


def safe_name(key):
    s, tr, f = key
    n = '__'.join(x for x in (s.replace('&mut ', 'refmut_').replace('&', 'ref_'), tr, f) if x)
    return re.sub(r'\W', '_', n.replace('>', ''))


def mentions_capacity(clauses):
    return any(c[k] == '.' and c[k + 1] == 'capacity' for c in clauses for k in range(len(c) - 1))


class Gen:
    """Accumulates the generated module and remembers which lines hold which clause."""

    def __init__(self):
        self.lines, self.where = [], {}

    def add(self, text, tag=None):
        for l in text.split('\n'):
            self.lines.append(l)
            if tag:
                self.where[len(self.lines)] = tag


def join(ts):
    return ' '.join(ts)


def is_pattern(name):
    return any(c in name for c in '*?[')


def base_name(name):
    return re.sub(r'__(nocap|given)$', '', name)


def note_for(notes, name):
    """The note for an obligation: its own (a note for `X` also covers `X__nocap`), else that of
    the first pattern that matches it."""
    base = base_name(name)
    for n in (name, base):
        if n in notes:
            return notes[n]
    return next((v for k, v in notes.items() if is_pattern(k) and fnmatch.fnmatchcase(base, k)), None)


def hint_lines(proofs, name, pos):
    """Hint blocks for an obligation: those of the patterns that match it (`*`: every obligation),
    in file order, then its own (a hint for `X` also covers `X__nocap`)."""
    h, base = proofs['hints'], base_name(name)
    out = [l for (k, p), body in h.items() if p == pos and is_pattern(k) and fnmatch.fnmatchcase(base, k) for l in body]
    return out + h.get((name, pos), h.get((base, pos), []))


def hide_lines(proofs, name):
    """`hide(f);` lines (a function's header, so they come first) for the `@hide` markers that
    match. Hiding a definition only takes facts away from the solver."""
    base = base_name(name)
    return [f'hide({f});' for k, f in proofs['hides'] if fnmatch.fnmatchcase(base, k)]


def rlimit_attr(proofs, name):
    """The `#[verifier::rlimit(n)]` of the first `@rlimit` marker that matches (more resources for
    the solver; it cannot change what is proved)."""
    base = base_name(name)
    n = next((n for k, n in proofs.get('rlimits', []) if fnmatch.fnmatchcase(base, k)), None)
    return f'#[verifier::rlimit({n})]\n' if n else ''


def emit_fn(gen, name, generics, recv, self_ty, params, ret, where, requires, ensures, body,
            attrs='', axioms=(), recv_lt='', rlimit=''):
    if recv in ('&', '&mut') and not recv_lt and ret and any('&' in retok(x) or "'_" in x for _, x in params):
        rts = retok(ret[1])  # Rust ties an elided lifetime in the result to `self`: `slf` is not `self`
        new = []
        for k, tok in enumerate(rts):
            new.append("'slf" if tok == "'_" else tok)
            if tok == '&' and not (k + 1 < len(rts) and rts[k + 1].startswith("'")):
                new.append("'slf")
        if new != rts:
            ret, recv_lt, generics = (ret[0], join(new)), "'slf", ', '.join(x for x in ("'slf", generics) if x)
    # lifetimes that only a clause names (`impl<'a> ..SpecImpl<&'a str>` next to `impl ..<&str>`)
    known = set(re.findall(r"'\w+", generics or '')) | {"'static", "'_"}
    extra = sorted({x for cl in (requires, ensures) for c, _ in cl or () for x in c if re.fullmatch(r"'[a-z]\w*", x)} - known)
    if extra:
        generics = ', '.join(extra + ([generics] if generics else []))
    lt = recv_lt + ' ' if recv_lt else ''
    recv_param = {'&': f'slf: &{lt}{self_ty}', '&mut': f'slf: &{lt}mut {self_ty}', 'self': f'slf: {self_ty}',
                  None: None}[recv]
    ps = ', '.join([p for p in [recv_param] if p] + [f'{n}: {t}' for n, t in params])
    rt = f' -> ({ret[0]}: {ret[1]})' if ret and ret[0] else (f' -> {ret[1]}' if ret else '')
    if not attrs:  # `x == y` in `ensures` is proved field by field / element by element (`=~=`)
        gen.add('#[verifier::auto_ext_equal(assert, assert_by, ensures)]', (name, 'sig', None))
    if rlimit:
        gen.add(rlimit.strip(), (name, 'sig', None))
    gen.add(f'{attrs}fn {name}{"<" + generics + ">" if generics else ""}({ps}){rt}', (name, 'sig', None))
    if where:
        gen.add(f'    where {where},', (name, 'sig', None))
    for kw, cl in (('requires', requires), ('ensures', ensures)):
        if cl:
            gen.add(f'    {kw}', (name, 'sig', None))
            for c, orig in cl:
                gen.add(f'        {join(c)},', (name, kw, orig))
    gen.add('{', (name, 'body', None))
    if axioms and not attrs:
        gen.add('    proof {', (name, 'body', None))
        gen.add('        broadcast use ' + ', '.join('gold_defs::' + a for a in axioms) + ';', (name, 'body', None))
        gen.add('    }', (name, 'body', None))
    for l in body:
        gen.add('    ' + l, (name, 'body', None))
    gen.add('}', (name, 'body', None))
    gen.add('')


def maybe_unsized(self_ty, *texts):
    """Whether the type `self_ty` is a type parameter that the generics or where clauses `texts`
    bound by `?Sized` (then `*slf` cannot be moved into a ghost variable)."""
    name = (self_ty or '').strip()
    if name == 'str' or name.endswith('OsStr') and 'ffi' in retok(name):
        return True
    return bool(IDENT_RE.match(name)) and any(
        re.search(r'(?:^|[<,(\s])' + re.escape(name) + r'\s*:[^,;{]*\?\s*Sized', t or '') for t in texts)


def side_sig(rec, cx):
    """(generics, params, return, where) of a function record, rewritten for the generated module."""
    ty = lambda s: join(rewrite(retok(s), cx)) if s else s
    params = [(n, ty(t)) for n, t in rec.sig.params]
    ret = (rec.sig.ret_name or 'ret', ty(rec.sig.ret_type)) if rec.sig.ret_type else None
    if ret and rec.sig.ret_type.strip() == 'Self':  # `impl Default for &'_ T`: no elided lifetime in a result
        ret = (ret[0], ret[1].replace("'_", "'static"))
    generics = ', '.join(x for x in (rec.gen, rec.sig.generics) if x)
    where = ', '.join(x for x in (getattr(rec, 'impl_where', ''), rec.sig.where) if x)
    return generics, params, ret, ty(where)


def turbofish(rec, impl_too=False):
    """`::<T, ..>` for a function with a type parameter that its parameters' types do not mention
    (nothing else would determine it in a call)."""
    gens = [g for g in split_commas(retok(', '.join(x for x in ((rec.gen if impl_too else ''), rec.sig.generics) if x)))
            if g and not g[0].startswith("'")]
    names = [g[1] if g[0] == 'const' else g[0] for g in gens]
    said = {x for _, ty in rec.sig.params for x in retok(ty)} | (set(retok(rec.self_ty or '')) if rec.sig.receiver else set())
    if all(n in said for n in names) or 'impl' in said:
        return ''
    return '::<' + ', '.join(names) + '>'


def call_expr(rec, cx, args):
    """How the generated module calls the function of a record."""
    if rec.self_ty:
        if rec.trait:
            tcore = core_type(rec.trait)[1]
            tp = cx.verified.trait_path(tcore)
            if tp:  # with the impl's trait arguments
                tr = retok(rec.trait)
                tp += join(rewrite(tr[tr.index('<'):], cx)) if '<' in tr else ''
            else:
                tp = join(rewrite(retok(rec.trait), cx))
            c = f'<{cx.self_ty} as {tp}>::{rec.sig.name}({args})'
        else:
            c = f'<{cx.self_ty}>::{rec.sig.name}{turbofish(rec)}({args})'
    else:
        c = '::'.join(('crate',) + rec.mp + (rec.sig.name,)) + f'({args})'
    return f'unsafe {{ {c} }}' if rec.unsafe else c


def at(cx, mp):
    """The same context, for a clause written in module `mp` (a trait declaration's clauses)."""
    return Ctx(**{**cx.__dict__, 'mp': mp})


def make_ctx(side, rec, src, verified, gold, inv_type):
    gold_names = gold.copied if side == 'gold' else set()
    self_ty = join(rewrite(retok(rec.self_ty), Ctx(side=side, mp=rec.mp, src=src, verified=verified,
                                                   gold_names=gold_names, self_ty=None, self_traits=())))\
        if rec.self_ty else None
    traits = [core_type(rec.trait)[1]] if rec.trait else []
    # supertraits of the impl's trait (and the traits implemented for the type) declare `Self::X`
    for tr, t in verified.traits.items():
        if tr not in traits:
            traits.append(tr)
    own = join(rewrite(retok(rec.trait), Ctx(side=side, mp=rec.mp, src=src, verified=verified, gold_names=gold_names,
                                             gold=gold, self_ty=self_ty, self_traits=()))) \
        if rec.trait and core_type(rec.trait)[1] not in verified.traits else None
    return Ctx(side=side, mp=rec.mp, src=src, verified=verified, gold=gold, gold_names=gold_names,
               self_ty=self_ty, self_traits=traits, inv_type=inv_type, own_trait=own)


# `x@` in a gold contract becomes `x.gv()` when the type of `x` is a crate type with a gold `View`, or
# is not known to this script (`self.num_args->0@`): for the std types, `gv` is vstd's `@`.
STD_VIEWS = '''impl<T: GoldView + ?Sized> GoldView for &T {
    type V = T::V;
    open spec fn gv(&self) -> T::V { (**self).gv() }
}
''' + ''.join(f'''impl{g} GoldView for {t} {{
    type V = {v};
    open spec fn gv(&self) -> {v} {{ self@ }}
}}
''' for g, t, v in [('', 'str', 'Seq<char>'), ('', 'String', 'Seq<char>'), ('<T>', 'Vec<T>', 'Seq<T>'),
                    ('<T>', '[T]', 'Seq<T>'), ('<T, const N: usize>', '[T; N]', 'Seq<T>'),
                    ('<Idx>', 'core::ops::RangeInclusive<Idx>', 'vstd::std_specs::range::RangeInclusiveView<Idx>')])


def def_label(d):
    """How the report names a gold definition."""
    toks = d.doc.toks
    if d.kind in ('view', 'inherent'):
        return f"{'View for ' if d.kind == 'view' else 'impl '}{impl_parts(d.doc.text, toks, d.it)[2]}"
    return toks[d.it.kw + 1 + (d.kind == 'broadcast_group')].t


def generate(gold, verified, proofs, invariant, excluded):
    """The generated module (obligations and gold definitions) and one result per gold contract."""
    inv_type = None
    if invariant:
        inv_item = next((d for d in gold.defs if d.kind == 'fn' and d.doc.toks[d.it.kw + 1].t == invariant), None)
        if inv_item is None:
            sys.exit(f'invariant {invariant!r} is not a gold spec function')
        inv_type = core_type(parse_sig(inv_item.doc.text, inv_item.doc.toks, inv_item.it).params[0][1])[1]
    g = Gen()
    g.add('//! GENERATED by compare_specs.py from the gold spec and the verified crate. Do not edit.')
    g.add('#![allow(unused_imports, unused_variables, unused_mut, dead_code, non_snake_case, unused_parens)]')
    g.add('use vstd::prelude::*;\nuse crate::*;')
    contract_mps = sorted({r.mp for rs in verified.fns.values() for r in rs} |
                          {t.mp for t in verified.traits.values()})
    for line in import_block(verified, contract_mps):
        g.add(line)
    for name in sorted(verified.traits):  # every trait's methods, without adding names
        if verified.visible_at_root(verified.traits[name].mp, name):  # (not a trait of a private module)
            g.add(f'use {verified.trait_path(name)} as _;')
    if gold.copied & verified.names:  # some gold names are the crate's too: always `gold_defs::x`
        g.add('use self::gold_defs::{GoldView' + (', GoldInv' if inv_type else '') + '};')
    else:  # no clash: proofs may also name gold definitions directly
        g.add('use self::gold_defs::*;')
    g.add('\nverus! {\n')
    # ---- gold definitions, in their own module
    g.add('// ---- gold spec definitions (closed -> open, `View` -> `GoldView`) ----')
    g.add('pub(crate) mod gold_defs {')
    g.add('use vstd::prelude::*;\nuse crate::*;')
    for line in import_block(gold, sorted({d.mp for d in gold.usable}), local_only=True):
        m = re.fullmatch(r'use (\S+?)(?: as (\w+))?;', line)
        if m and gold.types:  # an import of a gold type that `@type` maps
            vp = dict(gold.types).get(m.group(1))
            if vp:
                line = f'use {vp} as {m.group(2) or m.group(1).split("::")[-1]};'
        g.add(line)
    g.add('\npub(crate) trait GoldView {\n    type V;\n    spec fn gv(&self) -> Self::V;\n}\n')
    g.add(STD_VIEWS)
    for d in verified.defs:  # `x->Variant_0` of enums outside `verus!`, which `verus!` would define
        if d.kind != 'enum' or not verus_attr(d.doc.toks, d.it.start, d.it.kw):
            continue
        toks, (lo, hi) = d.doc.toks, d.it.body
        ename = toks[d.it.kw + 1].t
        egen = text_of(d.doc.text, toks, d.it.kw + 3, lo - 2) if toks[d.it.kw + 2].t == '<' else ''
        fns = []
        for v in split_top(toks, lo + 1, hi):
            k = next((x for x in range(len(v)) if v[x].t == '(' and IDENT_RE.match(v[x - 1].t)
                      and not any(v[y].t == '#' and match_close(v, y + 1) > x for y in range(x))), None)
            if k is not None:
                tys = split_top(v, k + 1, match_close(v, k), angle=True)
                if len(tys) == 1 and egen and text_of(d.doc.text, tys[0], 0, len(tys[0]) - 1) == egen:
                    fns.append(f'    pub(crate) open spec fn arrow_{v[k - 1].t}_0(self) -> {egen} {{\n'
                               f'        match self {{ Self::{v[k - 1].t}(x) => x, _ => arbitrary() }}\n    }}')
        if fns:
            path = '::'.join(('crate',) + d.mp + (ename,))
            g.add(f'impl<{egen}> {path}<{egen}> {{\n' + '\n'.join(fns) + '\n}\n')
    if inv_type:
        g.add('pub(crate) trait GoldInv {\n    spec fn gold_inv(&self) -> bool;\n}\n')
        g.add(f'// convention: `x@.valid()` on a {inv_type} is read as the gold invariant `{invariant}`')
        g.add(f'impl<T> GoldInv for {inv_type}<T> {{\n    open spec fn gold_inv(&self) -> bool {{\n'
              f'        {invariant}(self)\n    }}\n}}\n')
    cx_defs = Ctx(side='gold', verified=verified)
    for d in gold.usable:
        text = rewrite_def_text(d, cx_defs, gold)
        for gp, vp in gold.types:  # `@type`: a path written out in a definition
            text = re.sub(r'(?<![\w:])' + r'\s*::\s*'.join(map(re.escape, gp.split('::'))) + r'(?![\w:])', vp, text)
        g.add(text + '\n', ('gold_def', (d.doc.label, d.doc.toks[d.it.start].s), def_label(d)))
    for name, text in gold.interpreted.items():
        body = re.sub(r'^(?:pub\S*\s+)?(?:open\s+|closed\s+)?', '', text)
        g.add(f'// @interpret {name} (from the proofs file)\npub(crate) open {body}\n')
    for name, (path, vty, expr) in gold.extra_views.items():
        g.add(f'// @view {path} (from the proofs file)\nimpl GoldView for {path} {{\n    type V = {vty};\n'
              f'    open spec fn gv(&self) -> {vty} {{\n        {expr}\n    }}\n}}\n')
    g.add('} // mod gold_defs')
    g.add('\n// ---- proofs (lemmas from the proofs file) ----')
    g.add(proofs['lemmas'])
    g.add('// ---- obligations ----\n')
    # Verus verifies modules in parallel, and the functions of one module one after the other: the
    # obligations are spread over `SHARDS` submodules (each sees everything of this one).
    main_g, shards = g, [Gen() for _ in range(SHARDS)]

    results = []
    pairs = []  # (key, gold record, verified records of the same function, trusted there)
    for key in sorted(gold.fns):
        grecs = gold.fns[key]
        for grec in grecs:
            vrecs = verified.fns.get(key, [])
            if len({r.mp for r in grecs}) > 1:  # types of the same name in several modules
                k = (key[0] + '@' + '.'.join(grec.mp), key[1], key[2])
                pairs.append((k, grec, [v for v in vrecs if v.mp == grec.mp], (key, grec.mp) in verified.trusted_at))
            else:
                pairs.append((key, grec, vrecs, key in verified.trusted))
    for n_pair, (key, grec, vrecs, is_trusted) in enumerate(pairs):
        g = shards[n_pair % SHARDS]
        greq, gens = gold.contract(grec)
        if not greq and not gens:
            continue
        r = Item(key=key, name=safe_name(key), wrappers=[], note='', h2a=None, errors={}, ext_body=False)
        results.append(r)
        if len(vrecs) > 1:
            vrecs = [v for v in vrecs if v.mp == grec.mp] or vrecs[:1]
        if not vrecs:
            r.note = 'trusted in the verified crate' if is_trusted else 'no verified counterpart'
            continue
        vrec = vrecs[0]
        r.ext_body = vrec.external_body
        gcx = make_ctx('gold', grec, gold, verified, gold, inv_type)
        vcx = make_ctx('claude', vrec, verified, verified, gold, inv_type)
        gen_txt, gparams, gret, gwhere = side_sig(grec, gcx)
        env = {'slf': core_type(gcx.self_ty)[1] if gcx.self_ty else None,
               **{n: core_type(t)[1] for n, t in gparams}}
        if gret:
            env[gret[0]] = core_type(gret[1])[1]
        used = set()
        for cl in greq + gens:
            ts = rewrite(cl[0], at(gcx, cl[2]), cl[3], env.keys())
            for k, t in enumerate(ts):
                if t == '@':
                    used.add(expr_type(ts, expr_before(ts, k), k, env, verified.field_types))
            used |= {cl[0][k] for k in range(len(cl[0]))} & (gold.uninterp - gold.axiom_covered)
        holes = (used & gold.placeholder_types) | (used & gold.uninterp)
        if holes:
            r.note = 'gold placeholder (uses ' + ', '.join(sorted(holes)) + ')'
            continue
        # Claude => gold
        args = ', '.join((['slf'] if grec.sig.receiver else []) + [n for n, _ in gparams])
        rw = lambda cl, nocap=False: rewrite_contract(cl[0], at(gcx, cl[2]), env, cl[3], nocap)
        needs_nocap = mentions_capacity([c[0] for c in greq + gens]) or any(
            rw(c, True) != rw(c) for c in greq + gens)
        variants = [('', False)] + ([('__nocap', True)] if needs_nocap else [])
        given = [x for pat, x in proofs.get('givens', []) if fnmatch.fnmatchcase('claude_implies_gold__' + r.name, pat)]
        for suffix, nocap in variants + ([('__given', 'given')] if given else []):
            name = 'claude_implies_gold__' + r.name + suffix
            is_given, tag = nocap == 'given', nocap
            nocap = nocap is True
            if name in excluded:
                r.errors[name] = excluded[name]
                r.wrappers.append((name, tag))
                continue
            rq = [(rw(c, nocap), c[1]) for c in greq if not (nocap and mentions_capacity([c[0]]))]
            rq += [(retok(x), f'[@given] {x}') for x in given if is_given]
            en = []
            for c in gens:
                if nocap and mentions_capacity([c[0]]):
                    continue
                new = rw(c, nocap)
                changed = nocap and new != rw(c)
                en.append((new, c[1] + (' [without capacity]' if changed else '')))
            call = proofs['calls'].get(name) or proofs['calls'].get(base_name(name)) \
                or call_expr(vrec, gcx, args)
            body = hide_lines(proofs, name)
            if grec.sig.receiver and not maybe_unsized(gcx.self_ty, gen_txt, gwhere):
                body.append('let ghost pre = ' + ('*slf;' if grec.sig.receiver in ('&', '&mut') else 'slf;'))
            body += hint_lines(proofs, name, 'before')
            body.append(f'let ret = {call};' if gret else f'{call};')
            body += hint_lines(proofs, name, 'after')
            if gret:
                body.append('ret')
            emit_fn(g, name, gen_txt, grec.sig.receiver, gcx.self_ty, gparams, gret, gwhere, rq, en, body,
                    axioms=gold.axioms, recv_lt=grec.sig.recv_lt, rlimit=rlimit_attr(proofs, name))
            r.wrappers.append((name, tag))
        # gold => Claude: functions whose verified contract says something
        vreq, vens = verified.contract(vrec)
        if not vreq and not vens:
            continue
        gname = 'gold_contract__' + r.name
        hname = 'gold_implies_claude__' + r.name
        r.h2a = hname
        if hname in excluded or gname in excluded:
            r.errors[hname] = excluded.get(hname) or excluded.get(gname)
            continue
        rq = [(rw(c), c[1]) for c in greq]
        en = [(rw(c), c[1]) for c in gens]
        emit_fn(g, gname, gen_txt, grec.sig.receiver, gcx.self_ty, gparams, gret, gwhere, rq, en,
                ['unimplemented!()'], attrs='#[verifier::external_body]\n', recv_lt=grec.sig.recv_lt)
        agen, aparams, aret, awhere = side_sig(vrec, vcx)
        aenv = {'slf': core_type(vcx.self_ty)[1] if vcx.self_ty else None,
                **{n: core_type(t)[1] for n, t in aparams}}
        if aret:
            aenv[aret[0]] = core_type(aret[1])[1]
        arq = [(rewrite_contract(c[0], at(vcx, c[2]), aenv, c[3]), c[1]) for c in vreq]
        aen = [(rewrite_contract(c[0], at(vcx, c[2]), aenv, c[3]), c[1]) for c in vens]
        aargs = ', '.join((['slf'] if vrec.sig.receiver else []) + [n for n, _ in aparams])
        call = proofs['calls'].get(hname) or f'{gname}{turbofish(vrec, True)}({aargs})'
        body = hide_lines(proofs, hname)
        if vrec.sig.receiver and not maybe_unsized(vcx.self_ty, agen, awhere):
            body.append('let ghost pre = ' + ('*slf;' if vrec.sig.receiver in ('&', '&mut') else 'slf;'))
        body += hint_lines(proofs, hname, 'before')
        body.append(f'let ret = {call};' if aret else f'{call};')
        body += hint_lines(proofs, hname, 'after')
        if aret:
            body.append('ret')
        emit_fn(g, hname, agen, vrec.sig.receiver, vcx.self_ty, aparams, aret, awhere, arq, aen, body,
                axioms=gold.axioms, recv_lt=vrec.sig.recv_lt, rlimit=rlimit_attr(proofs, hname))
    g = main_g
    for i, sh in enumerate(shards):
        g.add(f'mod ob_{i} {{\nuse super::*;')
        base = len(g.lines)
        g.lines += sh.lines
        g.where.update({base + k: v for k, v in sh.where.items()})
        g.add('}')
    g.add('} // verus!')
    return g, results


def free_spec_fns(src):
    """{name: [(module, Item)]} of the free spec functions of a source (not uninterpreted)."""
    out = collections.defaultdict(list)
    for d in src.defs:
        if d.kind == 'fn' and 'spec' in d.it.mods and 'uninterp' not in d.it.mods:
            out[d.doc.toks[d.it.kw + 1].t].append((d.mp, d))
    return out


def normalized_fn(src, d, names):
    """A free spec function's mode and tokens from `fn` to its end, with every path to a function
    of `names` reduced to the function's name (where a definition lives does not change what it
    means), and the functions of `names` it refers to: (module, name), the module None when a path
    does not tell (an alias)."""
    toks = [t.t for t in d.doc.toks[d.it.kw:d.it.end + 1]]
    declared = binders(toks) | {toks[j] for j in range(len(toks) - 1) if toks[j + 1] == ':'}  # params
    out, refs, k = [], set(), 0
    while k < len(toks):
        t = toks[k]
        prev = out[-1] if out else ''
        if IDENT_RE.match(t) and prev not in ('.', '::') and k + 1 < len(toks) and toks[k + 1] == '::':
            e = path_end(toks, k)
            if toks[e] in names:
                segs = [toks[x] for x in range(k, e + 1, 2)]
                up = list(d.mp)
                if segs[0] == 'crate':
                    mp = tuple(segs[1:-1])
                elif segs[0] == 'self':
                    mp = d.mp + tuple(segs[1:-1])
                elif segs[0] == 'super':
                    while segs and segs[0] == 'super':
                        up, segs = up[:-1], segs[1:]
                    mp = tuple(up) + tuple(segs[:-1])
                elif segs[0] in src.mod_items.get(d.mp, ()):
                    mp = d.mp + tuple(segs[:-1])
                else:
                    mp = None
                out.append(toks[e])
                refs.add((mp, toks[e]))
                k = e + 1
                continue
        if IDENT_RE.match(t) and prev not in ('.', '::') and t in names and k > 1 and t not in declared:
            refs.add((d.mp if any(m == d.mp for m, _ in names[t]) else None, t))
        out.append(t)
        k += 1
    return tuple([m for m in d.it.mods if m in ('spec', 'proof')] + out), refs


def same_free_fns(gold, verified):
    """Gold free spec functions that the verified crate defines identically, up to where the
    functions they call live (`normalized_fn`): exactly one verified free spec function of the same
    name, the same mode, signature and body, and every gold function it calls the same too (to a
    fixed point). Gold contracts and definitions then mean the crate's function, as for same-named
    types, traits and identical inherent spec methods. {(gold module, name): crate path}."""
    gfns, vfns = free_spec_fns(gold), free_spec_fns(verified)
    gnorm = {(mp, n): normalized_fn(gold, d, gfns) for n, ds in gfns.items() for mp, d in ds}
    vnorm = {(mp, n): normalized_fn(verified, d, vfns) for n, ds in vfns.items() for mp, d in ds}

    def target(fns, norm, mp, r):  # the function a call refers to, or None if that is not known
        if mp is not None and (mp, r) in norm:
            return mp, r
        ms = [m for m, _ in fns.get(r, [])]
        return (ms[0], r) if len(ms) == 1 else None
    same = {}  # (gold module, name) -> verified module
    for (mp, n), (toks, _) in gnorm.items():
        ms = [vmp for vmp, _ in vfns.get(n, []) if vnorm[(vmp, n)][0] == toks and verified.visible_at_root(vmp, n)]
        if len(ms) == 1:
            same[(mp, n)] = ms[0]
    while True:  # each call must mean the same function on both sides
        bad = set()
        for k, vmp in same.items():
            vcalls = {r: target(vfns, vnorm, m, r) for m, r in vnorm[(vmp, k[1])][1]}
            for m, r in gnorm[k][1]:
                g = target(gfns, gnorm, m, r)
                if g is None or g not in same or (same[g], r) != vcalls.get(r):
                    bad.add(k)
        if not bad:
            return {k: '::'.join(('crate',) + vmp + (k[1],)) for k, vmp in same.items()}
        for k in bad:
            del same[k]


def reachable(gold, verified, proofs, usable, named, dropped):
    """The gold definitions that the comparison needs: those whose names the gold contracts of the
    functions compared (or the proofs file) use, directly or through other gold definitions. A gold
    spec of a function without a verified counterpart is not compared, so what only it uses is not
    copied. Definitions in `dropped` (they do not compile next to the verified crate) are left out;
    an obligation that uses one is reported as not compiling."""
    def toks_of(d):
        return {t.t for t in d.doc.toks[d.it.start:d.it.end + 1]}

    def ident(d):
        return (d.doc.label, d.doc.toks[d.it.start].s)
    used = set(retok(proofs['lemmas'])) | {t for _, f in proofs['hides'] for t in retok(f)} | {t for h in proofs['hints'].values() for l in h for t in retok(l)}
    used |= {t for v in gold.interpreted.values() for t in retok(v)}
    for key, recs in gold.fns.items():
        if key in verified.fns:
            req, ens = gold.contract(recs[0])
            used |= {t for c in req + ens for t in c[0]}
    left, keep = [d for d in usable if ident(d) not in dropped], []
    vtypes = {d.doc.toks[d.it.kw + 1].t for d in verified.defs if d.kind in ('struct', 'enum')}
    while True:
        new = []
        for d in left:
            toks = d.doc.toks
            if d.kind == 'inherent':
                need = any(toks[m.kw + 1].t in used for m in d.members)
            elif d.kind == 'view':
                t = core_type(impl_parts(d.doc.text, toks, d.it)[2])[1]  # (not of a type unknown to Verus)
                need = t not in verified.trusted_types or t in verified.declared_types or t in vtypes
            elif d.kind == 'broadcast_use':
                need = False
            else:
                name = toks[d.it.kw + 1 + (d.kind == 'broadcast_group')].t
                need = name in used or ('axiom' in d.it.mods and bool(toks_of(d) & gold.uninterp & used))
            if need:
                new.append(d)
        if not new:
            break
        for d in new:
            left.remove(d)
            keep.append(d)
            used |= toks_of(d)
    kept = {id(d) for d in keep}
    usable = [d for d in usable if id(d) in kept]
    names = {(d.mp, d.doc.toks[d.it.kw + 1 + (d.kind == 'broadcast_group')].t) for d in usable
             if d.kind not in ('view', 'inherent', 'broadcast_use')}
    gold.axioms = [a for a in gold.all_axioms if any(n == a for _, n in names)]
    return usable, [x for x in named if x in names or x[1] in gold.interpreted]


def prepare_gold(gold, verified, proofs, dropped=frozenset()):
    """Which gold definitions are copied (and how they are referred to), and the interpretations."""
    gold.types = list(proofs.get('types', []))
    gold.all_axioms = list(gold.axioms)
    gold.extra_views = {p.split('::')[-1]: (p, v, e) for p, v, e in proofs.get('views', [])}
    gold.interpreted = {}
    for name in proofs['interprets']:
        if name not in gold.uninterp:
            if name in gold.uninterp_text:
                continue  # its `cfg` does not hold with these features (the lemmas' `cfg` must match)
            sys.exit(f'@interpret {name}: not an uninterpreted function of the gold spec')
        m = re.search(r'^\s*(?:pub\S*\s+)?(?:open\s+|closed\s+)?spec\s+fn\s+' + re.escape(name) + r'\b.*?^\}',
                      proofs['lemmas'], re.M | re.S)
        if not m:
            sys.exit(f'@interpret {name}: the proofs file does not define `spec fn {name}`')
        proofs['lemmas'] = proofs['lemmas'].replace(m.group(0), f'// (spec fn {name}: see gold_defs)')
        gold.uninterp.discard(name)
        gold.interpreted[name] = m.group(0).strip()
    gold.finish()
    # Ghost types (models such as `ArgView`) that both specs define under one name with different
    # definitions: the gold one is copied, as a type of its own, so gold contracts keep their meaning.
    def ghost_types(src):
        out = {}
        for d in src.defs:
            if d.kind in ('struct', 'enum') and 'ghost' in d.it.mods:
                out[(d.mp, d.doc.toks[d.it.kw + 1].t)] = tuple(t.t for t in d.doc.toks[d.it.kw:d.it.end + 1])
        return out
    gg, vg = ghost_types(gold), ghost_types(verified)
    # (also a gold type, ghost or not, whose name the verified crate uses in another module)
    vt = {(d.mp, d.doc.toks[d.it.kw + 1].t) for d in verified.defs if d.kind in ('struct', 'enum')}
    vg_names = {n for _, n in vg}
    for d in gold.defs:
        if d.kind in ('struct', 'enum'):
            k = (d.mp, d.doc.toks[d.it.kw + 1].t)
            if k not in vt and k[1] in vg_names:
                gg.setdefault(k, None)
    gold.own_types = {k for k, b in gg.items() if b is None or vg.get(k) != b}
    own_names = {n for _, n in gold.own_types} | {
        d.doc.toks[d.it.kw + 1].t for d in gold.defs if d.kind in ('struct', 'enum')
        and d.doc.toks[d.it.kw + 1].t not in verified.names}
    # A gold inherent spec method that the verified type defines too, identically (mode, signature
    # and body): gold contracts mean the crate's method, as for same-named types and traits. The
    # other gold inherent spec methods are renamed `gold_..` and copied.
    # Types are named by their last path segment, so the impls of same-named types of different
    # modules share a key: every gold impl of the key must have an identical verified impl in the
    # same module. A gold method whose body calls a gold spec method that is not the same (it is
    # copied, renamed), or names a gold definition that is copied, means something else than the
    # crate's identical text: it is not the same either (to a fixed point).
    same = {k for k, gs in gold.inherent_bodies.items()
            if all(any(vmp == gmp and vb == gb for vmp, vb in verified.inherent_bodies.get(k, []))
                   for gmp, gb in gs)}
    gold_free = {toks_name for d in gold.defs if d.kind in ('fn', 'const', 'static')
                 for toks_name in [d.doc.toks[d.it.kw + 1].t]} - gold.interpreted.keys()
    while True:
        renamed = {m for (t, m) in gold.inherent_spec if (t, m) not in same}
        bad = set()
        for k in same:
            for _, body in gold.inherent_bodies[k]:
                b = list(body)
                calls = {b[j + 1] for j in range(len(b) - 2) if b[j] == '.' and b[j + 2] == '('}
                if calls & renamed or set(b) & gold_free:
                    bad.add(k)
        if not bad:
            break
        same -= bad
    gold.same_methods = same
    gold.inherent_spec -= gold.same_methods
    # A call `x.m(..)` whose receiver type is not known is renamed when every gold type with a spec
    # method `m` has it renamed (otherwise it keeps meaning the crate's `m`).
    # The methods of a copied gold type cannot clash with the crate's: they keep their names.
    gold.own_methods = {(t, m) for (t, m) in gold.inherent_spec if t in own_names}
    gold.inherent_spec -= gold.own_methods
    gold.renamed_everywhere = {m for (_, m) in gold.inherent_spec} - {m for (_, m) in same} \
        - {m for (_, m) in gold.own_methods}
    gold.same_fns = same_free_fns(gold, verified)
    usable, named = [], []  # named: (module, name) of each copied definition with a name
    for d in gold.defs:
        toks = d.doc.toks
        if d.kind == 'fn' and (d.mp, toks[d.it.kw + 1].t) in gold.same_fns:
            continue  # the verified crate defines it identically: gold contracts mean the crate's
        if d.kind == 'fn' and 'proof' in d.it.mods and 'axiom' not in d.it.mods:
            continue  # a claim without a proof
        if d.kind == 'broadcast_group':
            continue  # (of such claims)
        if d.kind == 'inherent' and all((core_type(d.self_ty)[1], toks[m.kw + 1].t) in gold.same_methods
                                        for m in d.members):
            continue
        if d.kind in ('struct', 'enum', 'union', 'trait', 'const', 'static', 'type'):
            name = toks[d.it.kw + 1].t
            if name in verified.names and (d.mp, name) not in gold.own_types:
                continue  # the verified crate has it: gold contracts mean the crate's
        if d.kind == 'fn' and 'uninterp' in d.it.mods and toks[d.it.kw + 1].t in gold.interpreted:
            continue
        usable.append(d)
        if d.kind not in ('view', 'inherent', 'broadcast_use'):
            named.append((d.mp, toks[d.it.kw + 1 + (d.kind == 'broadcast_group')].t))
    for name in gold.interpreted:  # an interpreted placeholder keeps its name
        mps = [d.mp for d in gold.defs if d.kind == 'fn' and d.doc.toks[d.it.kw + 1].t == name]
        named.append((mps[0] if mps else (), name))
    usable, named = reachable(gold, verified, proofs, usable, named, dropped)
    # All copied definitions share the module `gold_defs`: a name that several gold modules define
    # (e.g. in a module that a macro generates for each of its invocations) is qualified there by its
    # module, `a__b__name`; any other name is kept.
    mods_of = collections.defaultdict(set)
    for mp, n in named:
        mods_of[n].add(mp)
    gold.def_name = {(mp, n): n if len(mods_of[n]) == 1 or n in gold.interpreted else '__'.join(mp + (n,))
                     for mp, n in named}
    gold.unique = {n: n for n, ms in mods_of.items() if len(ms) == 1}
    gold.usable, gold.copied = usable, set(gold.def_name.values())
    # a gold function that is the crate's is referred to by the crate's path
    for (mp, n), path in gold.same_fns.items():
        gold.def_name[(mp, n)] = path
        mods_of[n].add(mp)
        gold.unique[n] = path if len(mods_of[n]) == 1 else gold.unique.pop(n, None)
    gold.unique = {n: v for n, v in gold.unique.items() if v}

# ------------------------------------------------------------------------------ proofs

FORBIDDEN = re.compile(r'\b(assume|admit|assume_specification|external_body|external_fn_specification|'
                       r'external_type_specification|uninterp|axiom|unsafe)\b|verifier::external|'
                       r'#\[verifier::(?!(?:via_fn|spinoff_prover|rlimit))')


def read_proofs(path):
    lemmas, hints, notes, cur, note, interprets, calls = [], {}, {}, None, None, [], {}
    types, views, hides, givens, rlimits = [], [], [], [], []
    if not os.path.exists(path):
        return {'lemmas': '', 'hints': {}, 'notes': {}, 'interprets': [], 'calls': {}, 'types': [], 'views': [], 'hides': []}
    for n, l in enumerate(open(path).read().split('\n'), 1):
        m = re.match(r'\s*//\s*@view\s+([A-Za-z_][\w:]*)\s*:\s*(.+?)\s+=\s+(.+?)\s*$', l)
        if m:
            if FORBIDDEN.search(m.group(3)):
                sys.exit(f'{path}:{n}: proofs may not use trusted constructs: {l.strip()}')
            views.append(m.groups())
            continue
        m = re.match(r'\s*//\s*@hide\s+(\S+)\s+([\w:]+|<[\w:]+ as [\w:]+>::\w+)\s*$', l)
        if m:
            hides.append(m.groups())
            continue
        m = re.match(r'\s*//\s*@rlimit\s+(\S+)\s+(\d+)\s*$', l)
        if m:
            rlimits.append(m.groups())
            continue
        m = re.match(r'\s*//\s*@given\s+(\S+)\s+(.+?)\s*$', l)
        if m:
            givens.append(m.groups())
            continue
        m = re.match(r'\s*//\s*@type\s+(\S+)\s+(\S+)\s*$', l)
        if m:
            if not all(re.fullmatch(r'[A-Za-z_]\w*(?:::[A-Za-z_]\w*)*', x) for x in m.groups()):
                sys.exit(f'{path}:{n}: @type takes two type paths: {l.strip()}')
            types.append(m.groups())
            continue
        m = re.match(r'\s*//\s*@interpret\s+(\S+)\s*$', l)
        if m:
            interprets.append(m.group(1))
            continue
        m = re.match(r'\s*//\s*@call\s+(\S+)\s+(.+?)\s*$', l)
        if m:
            if FORBIDDEN.search(m.group(2)):
                sys.exit(f'{path}:{n}: proofs may not use trusted constructs: {l.strip()}')
            calls[m.group(1)] = m.group(2)
            continue
        m = re.match(r'\s*//\s*@note\s+(\S+)\s*$', l)
        if m:
            note = m.group(1)
            notes[note] = []
            continue
        if note and re.match(r'\s*//', l):  # the note runs on to the last comment line
            notes[note].append(re.sub(r'^\s*//\s?', '', l).strip())
            continue
        note = None
        m = re.match(r'\s*//\s*@hint\s+(\S+)\s+(before|after)\s*$', l)
        if m:
            cur, depth = (m.group(1), m.group(2)), 0
            hints.setdefault(cur, [])
            continue
        code = l.split('//')[0]
        if FORBIDDEN.search(code):
            sys.exit(f'{path}:{n}: proofs may not use trusted constructs: {l.strip()}')
        if cur:
            if not code.strip():
                continue  # comments and blank lines around the hint block
            hints[cur].append(l)
            depth += code.count('{') - code.count('}')
            if depth == 0:  # the hint's `proof { }` block is complete
                cur = None
        else:
            lemmas.append(l)
    for key, body in hints.items():
        text = '\n'.join(body).strip()
        if text and not (text.startswith('proof {') and text.endswith('}')):
            sys.exit(f'{path}: hint {key[0]} {key[1]} must be a single `proof {{ ... }}` block')
        hints[key] = [l for l in body if l.strip()]
    lemma_text = '\n'.join(lemmas)
    for m in re.finditer(r'^\s*(?:pub\S*\s+)?((?:broadcast )?(?:open |closed )?(?:spec|proof|exec)?\s*fn)\s',
                         lemma_text, re.M):
        if not re.search(r'(spec|proof)\s*fn', m.group(1)):
            sys.exit(f'{path}: only `proof fn` and `spec fn` items are allowed: {m.group(0).strip()}')
    return {'lemmas': lemma_text, 'hints': hints, 'notes': {k: ' '.join(v) for k, v in notes.items()},
            'interprets': interprets, 'calls': calls, 'types': types, 'views': views, 'hides': hides, 'rlimits': rlimits,
            'givens': givens}

# ------------------------------------------------------------------------------ running


def find_root(path, what, allow_file):
    """The crate at `path`, or the one crate in the folder `path` (or a .rs file, for the gold)."""
    p = os.path.abspath(path)
    if allow_file and os.path.isfile(p) and p.endswith('.rs'):
        return p
    if not os.path.isdir(p):
        sys.exit(f'{what}: no such directory: {path}')
    is_crate = lambda d: os.path.exists(os.path.join(d, 'src', 'lib.rs'))
    if is_crate(p):
        return p
    if os.path.basename(p) == 'src' and is_crate(os.path.dirname(p)):
        return os.path.dirname(p)
    subs = [os.path.join(p, d) for d in sorted(os.listdir(p)) if is_crate(os.path.join(p, d))]
    if len(subs) == 1:
        return subs[0]
    sys.exit(f'{what}: {path} is not a crate (with src/lib.rs) or a folder with exactly one crate'
             + (' (found ' + ', '.join(os.path.basename(s) for s in subs) + ')' if subs else ''))


def workspace_of(crate):
    """The directory of the workspace that `crate` is a member of (its parent with a
    `[workspace]` manifest), or None."""
    d = os.path.dirname(crate)
    m = os.path.join(d, 'Cargo.toml')
    return d if os.path.exists(m) and re.search(r'^\[workspace\]', open(m).read(), re.M) else None


def cargo_features(crate, asked):
    """The features cfgs are read with: those of the command line, else (as cargo does) `default`;
    with every feature they enable, from Cargo.toml."""
    import tomllib
    table = tomllib.load(open(os.path.join(crate, 'Cargo.toml'), 'rb')).get('features', {})
    out, todo = set(), list(asked) or ['default']
    while todo:
        f = todo.pop()
        if f in table and f not in out:
            out.add(f)
            todo += table[f]
        elif f.startswith('dep:') or '/' in f:
            continue
    return out


def run_verus(args, crate, g):
    """`cargo verus focus` on the scratch crate (it has dependencies, so bare `verus` cannot build
    it), in a scratch workspace with the same manifest and lock file. No --features: the default
    features, as for cargo."""
    open(os.path.join(crate, 'src', 'gold_check.rs'), 'w').write('\n'.join(g.lines) + '\n')
    cmd = ['cargo', 'verus', 'focus', '--offline', '-p', os.path.basename(args.crate)]
    if args.features:
        cmd += ['--no-default-features', '--features', ','.join(args.features)]
    mods = ['gold_check', 'gold_check::gold_defs'] + [f'gold_check::ob_{i}' for i in range(SHARDS)]
    cmd += ['--', *args.verus_arg, *[x for m in mods for x in ('--verify-module', m)], '--num-threads', str(SHARDS),
            '--multiple-errors', '1000']
    env = dict(os.environ, CARGO_TERM_COLOR='never', CARGO_TARGET_DIR=os.path.join(
        workspace_of(args.crate), 'target', 'compare-specs-' + ('-'.join(args.features) or 'default')))
    r = subprocess.run(cmd, cwd=os.path.dirname(crate), env=env, capture_output=True, text=True)
    return r.stdout + r.stderr


def error_blocks(out):
    return [b for b in re.split(r'\n(?=(?:error|warning|note)(?:\[\w+\])?: )', out)
            if b.startswith('error') and 'aborting due' not in b and not b.startswith('error: could not compile')]


def macro_struct_fields(verified, d, edits):
    """For a struct that a `macro_rules!` invocation generates: the offsets, in the file that defines
    the macro, of its private fields (added to `edits`). False if the struct is not found there."""
    origin = getattr(d.doc, 'origin', None)
    if origin is None or origin[0] not in verified.macros:
        return False
    name, arm, b = origin
    mtext, arms, rel = verified.macros[name]
    _, lo, hi = arms[arm]
    mt = tokenize(mtext[lo:hi])
    dt = d.doc.toks
    want = dt[d.it.kw + 1].t
    ordinal = sum(1 for k in range(d.it.kw) if dt[k].t == 'struct' and dt[k + 1].t == want)
    for k in range(len(mt) - 2):
        if mt[k].t != 'struct':
            continue
        if mt[k + 1].t == want:
            j = k + 2
        elif mt[k + 1].t == '$' and b.get(mt[k + 2].t, '').strip() == want:
            j = k + 3
        else:
            continue
        if ordinal:  # the expansion keeps the order of the macro's items
            ordinal -= 1
            continue
        if j < len(mt) and mt[j].t == '<':
            j = match_angle(mt, j) + 1
        if j >= len(mt) or mt[j].t != '{':
            return False
        for f in split_top(mt, j + 1, match_close(mt, j), angle=True):
            x = 0
            while x < len(f) and f[x].t == '#':
                x = f.index(next(y for y in f[x:] if y.t == ']')) + 1
            if x < len(f) and f[x].t != 'pub':
                edits[rel].add(lo + f[x].s)
        return True
    return False


def open_fields(gold, verified, crate, every=False, pending=None):
    """Gold inherent spec methods and views are copied into `gold_defs`, but may read the private
    fields of the verified type they belong to. In the scratch copy of the verified crate, those
    types' private fields become `pub(crate)` (visibility only: no contract changes). Returns the
    names of the types changed. With `every`, every struct's private fields."""
    wanted = set()
    for d in gold.usable:
        if d.kind == 'inherent':
            wanted.add(core_type(d.self_ty)[1])
        elif d.kind == 'view':
            wanted.add(core_type(impl_parts(d.doc.text, d.doc.toks, d.it)[2])[1])
    edits, changed = collections.defaultdict(set), []
    for d in verified.defs + (verified.plain_structs if every else []):
        toks = d.doc.toks
        if d.kind != 'struct' or (toks[d.it.kw + 1].t not in wanted and not every):
            continue
        if ': ' in d.doc.label:  # a struct from a macro invocation: edit the macro's definition
            if macro_struct_fields(verified, d, edits):
                changed.append(toks[d.it.kw + 1].t)
            continue
        if d.it.body:
            lo, hi = d.it.body
        else:  # a tuple struct: `struct S<..>(..);`
            k = d.it.kw + 2
            if toks[k].t == '<':
                k = match_angle(toks, k) + 1
            if toks[k].t != '(':
                continue
            lo, hi = k, match_close(toks, k)
        for f in split_top(toks, lo + 1, hi, angle=True):
            k = 0
            while k < len(f) and f[k].t == '#':
                k = f.index(next(x for x in f[k:] if x.t == ']')) + 1
            if k < len(f) and f[k].t != 'pub':
                edits[d.doc.label].add(f[k].s)
        changed.append(toks[d.it.kw + 1].t)
    if pending is not None:  # applied with the other insertions (offsets are into the original files)
        for label, offsets in edits.items():
            pending[label] |= set(offsets)
    else:
        apply_insertions(crate, edits)
    return sorted(set(changed))


def apply_insertions(crate, edits):
    """Insert `pub(crate) ` at the given offsets of the files (offsets into the original text)."""
    for label, offsets in edits.items():
        path = os.path.join(crate, label)
        text = open(path).read()
        for o in sorted(set(offsets), reverse=True):
            text = text[:o] + 'pub(crate) ' + text[o:]
        open(path, 'w').write(text)


def open_modules(crate):
    """In the scratch copy, private modules become `pub(crate)`, so that the generated module can name
    their items (visibility only)."""
    for dirpath, _, files in os.walk(os.path.join(crate, 'src')):
        for f in files:
            if f.endswith('.rs') and f != 'gold_check.rs':
                path = os.path.join(dirpath, f)
                text = open(path).read()
                new = re.sub(r'^([ \t]*)mod (?!gold_check\b|tests\b)(\w+)(\s*[;{])', r'\1pub(crate) mod \2\3', text, flags=re.M)
                # private types too: gold definitions may name them
                new = re.sub(r'^([ \t]*)(struct|enum) (\w+)', r'\1pub(crate) \2 \3', new, flags=re.M)
                if new != text:
                    open(path, 'w').write(new)


def open_closed(crate):
    """`closed` spec functions -> `open(crate)` (or `open` when narrower than `pub`) in the files
    of the scratch copy. Returns how many."""
    n = 0
    for dirpath, _, files in os.walk(os.path.join(crate, 'src')):
        for f in files:
            if not f.endswith('.rs') or f == 'gold_check.rs':
                continue
            path = os.path.join(dirpath, f)
            text = open(path).read()
            new, k1 = re.subn(r'\bpub(\s+)closed(\s+(?:spec\s+)?fn)\b', r'pub\1open(crate)\2', text)
            new, k2 = re.subn(r'\b(pub\s*\([^)]*\)\s+)closed(\s+(?:spec\s+)?fn)\b', r'\1open\2', new)
            new, k3 = re.subn(r'(?<![\w)])(\s)closed(\s+spec\s+fn)\b', r'\1open(crate)\2', new)
            if new != text:
                open(path, 'w').write(new)
            n += k1 + k2 + k3
    return n


def show_definitions(gold, verified, crate, pending):
    """In the scratch copy of the verified crate: `closed` spec functions become `open(crate)`, so
    that their bodies (the meaning of the verified contracts) can be related to the gold definitions;
    the private functions that are compared become `pub(crate)`, so that the generated module can
    call them; and so do private proof functions, so that the proofs file can use the crate's lemmas.
    (The private fields that the opened bodies read are opened by `open_fields`.) Visibility only.
    Returns the names of the compared functions opened (the insertions go to `pending`)."""
    edits, names = pending, []

    def open_item(doc, it):  # `pub(crate)` before a private item (in a macro: in its definition)
        toks = doc.toks
        first = next((j for j in range(it.start, it.kw + 1) if toks[j].t in it.mods + ['fn']), it.kw)
        if ': ' not in doc.label:
            edits[doc.label].add(toks[first].s)
            return True
        origin = getattr(doc, 'origin', None)
        if origin is None or origin[0] not in verified.macros:
            return False
        mtext, arms, rel = verified.macros[origin[0]]
        _, lo, hi = arms[origin[1]]
        mt = [t for t in tokenize(mtext[lo:hi])]
        want = [t.t for t in toks[first:it.kw + 2]]  # modifiers, `fn`, name
        hits = [k for k in range(len(mt) - len(want) + 1) if [t.t for t in mt[k:k + len(want)]] == want
                and (k == 0 or mt[k - 1].t not in ('pub', ')'))]
        for k in hits:
            edits[rel].add(lo + mt[k].s)
        return bool(hits)
    for key in gold.fns:
        for rec in verified.fns.get(key, []):
            if rec.trait or rec.it.vis is not None:
                continue  # trait methods have no visibility
            if open_item(rec.doc, rec.it):
                names.append(fn_label(key))
    # the crate's lemmas, for the proofs file: private proof functions (free, or of inherent impls)
    for d in verified.defs:
        if d.kind == 'fn' and 'proof' in d.it.mods and d.it.vis is None:
            open_item(d.doc, d.it)
        elif d.kind == 'inherent':
            for m in d.members:
                if 'proof' in m.mods and m.vis is None:
                    open_item(d.doc, m)
    return sorted(set(names))


def run(args):
    features = cargo_features(args.crate, args.features)
    verified = Source(args.crate, features)
    verified.finish()
    verified.add_spec_impls(copy=False)

    def load_gold(dropped):
        proofs = read_proofs(args.proofs)
        gold = Source(args.gold, features, is_gold=True)
        gold.add_spec_impls(copy=True)
        prepare_gold(gold, verified, proofs, dropped)
        return gold, proofs
    dropped = {}  # gold definitions that do not compile next to the verified crate -> (name, message)
    gold, proofs = load_gold(dropped)
    tmp = tempfile.mkdtemp(prefix='compare-specs-')
    ws = os.path.join(tmp, 'ws')  # a workspace with the crate and the path dependency `clap_lex`
    crate = os.path.join(ws, os.path.basename(args.crate))
    wsrc = workspace_of(args.crate)
    os.makedirs(ws)
    manifest = open(os.path.join(wsrc, 'Cargo.toml')).read()
    head = re.search(r'^\[workspace\].*?(?=^\[(?!workspace)|\Z)', manifest, re.M | re.S).group(0)
    head = re.sub(r'members\s*=\s*\[.*?\]', 'members = ["clap_builder", "clap_lex"]', head, count=1, flags=re.S)
    head = re.sub(r'^(?:default-)members.*?\]\n', '', head, flags=re.M | re.S)
    open(os.path.join(ws, 'Cargo.toml'), 'w').write(head)
    shutil.copy(os.path.join(wsrc, 'Cargo.lock'), ws)
    shutil.copytree(os.path.join(wsrc, 'clap_lex'), os.path.join(ws, 'clap_lex'))

    def scratch(show):
        shutil.rmtree(crate, ignore_errors=True)
        shutil.copytree(args.crate, crate, ignore=shutil.ignore_patterns('target', '.verus-solver-log', '.verus-log'))
        open(os.path.join(crate, 'src', 'lib.rs'), 'a').write('\n#[cfg(verus_keep_ghost)]\nmod gold_check;\n')
        pending = collections.defaultdict(set)
        verified.opened = open_fields(gold, verified, crate, every=show, pending=pending)
        names = show_definitions(gold, verified, crate, pending) if show else None
        apply_insertions(crate, pending)
        if show:
            open_modules(crate)
        verified.shown = (open_closed(crate), names) if show else None
    show = True
    verified.mod_vis = {k: 'pub(crate)' for k in verified.mod_vis}  # (see `open_modules`)
    scratch(show)
    excluded = {}
    for _ in range(25):  # drop obligations whose generated code does not compile, then retry
        g, results = generate(gold, verified, proofs, args.invariant, excluded)
        out = run_verus(args, crate, g)
        if re.search(r'verification results:: \d+ verified, \d+ errors', out):
            break
        new, outside, bad_defs = {}, False, {}
        for b in error_blocks(out):
            locs = re.findall(r'(?:-->|:::) (\S+):(\d+):\d+', b)
            prim = next((int(l) for p, l in locs if p.endswith('gold_check.rs')), None)
            tag = g.where.get(prim) if prim else None
            if tag and tag[0] == 'gold_def':
                bad_defs.setdefault(tag[1], (tag[2], ' '.join(b.split('\n')[0].split())))
                continue
            if tag and tag[0] not in excluded:
                new.setdefault(tag[0], ' '.join(b.split('\n')[0].split()))
            outside |= prim is None and bool(locs)
        for n, m in list(bad_defs.values()) + list(new.items()):  # progress
            print(f'  retry without {n}: {m[:200]}', file=sys.stderr, flush=True)
        if bad_defs:
            dropped.update(bad_defs)
            gold, proofs = load_gold(dropped)
            gold.dropped = dropped
            excluded.clear()
            continue
        if outside and show:  # the opened definitions do not compile: compare without them
            open(os.path.join(tmp, 'verus_output_opened.txt'), 'w').write(out)
            verified.show_failed = next((' '.join(b.split('\n')[0].split()) + ' (' + ', '.join(
                f'{p}:{l}' for p, l in re.findall(r'(?:-->|:::) (\S+):(\d+):\d+', b)[:1]) + ')'
                for b in error_blocks(out) if not re.search(r'gold_check\.rs', b)), 'unknown error')
            print(f'  comparing without the closed definitions: {verified.show_failed}', file=sys.stderr, flush=True)
            show = False
            scratch(show)
            continue
        if not new:
            break  # an error outside the obligations: reported as such
        excluded.update(new)
    open(os.path.join(tmp, 'verus_output.txt'), 'w').write(out)
    if args.keep:
        print(f'kept: {crate}/src/gold_check.rs')
    return gold, verified, g, results, out, crate, tmp


def read_line(crate, path, line):
    try:
        root = crate if os.path.exists(os.path.join(crate, path)) else os.path.dirname(crate)
        return open(os.path.join(root, path)).read().split('\n')[line - 1].strip()
    except (OSError, IndexError):
        return ''


def classify(g, results, out, crate):
    m = re.search(r'verification results:: (\d+) verified, (\d+) errors', out)
    if not m:
        return None, error_blocks(out)
    failures, foreign = {}, []
    for block in error_blocks(out):
        if not block.startswith('error: '):
            continue
        msg = block.split('\n')[0][7:]
        locs = re.findall(r'(?:-->|:::) (\S+):(\d+):(\d+)', block)
        prim = next(((p, int(l)) for p, l, _ in locs if p.endswith('gold_check.rs')), None)
        tag = g.where.get(prim[1]) if prim else None
        if not tag or tag[0] == 'gold_def':
            # an error in a lemma or a gold definition: every result that depends on it is void
            where = f'{prim[0]}:{prim[1]}: {read_line(crate, prim[0], prim[1])}' if prim else 'unknown location'
            foreign.append(f'{msg} ({where})')
            continue
        name, role, clause = tag
        if role in ('requires', 'ensures') and msg.startswith('postcondition'):
            what = f'ensures: {clause}'
        elif msg.startswith('precondition'):
            # the source lines labeled `failed precondition` (a clause may span several lines)
            callee, cur_file, cur_start, cur_line = None, None, None, None
            for bl in block.split('\n'):
                fm = re.search(r'(?:-->|:::) (\S+):(\d+):\d+', bl)
                if fm:
                    cur_file, cur_start = fm.group(1), int(fm.group(2))
                lm = re.match(r'\s*(\d+) \|', bl)
                if lm:
                    cur_line = int(lm.group(1))
                if 'failed precondition' in bl and cur_file and cur_line:
                    callee = (cur_file, cur_line)
                    break
            text = ' '.join(read_line(crate, callee[0], l) for l in range(min(cur_start, callee[1]), callee[1] + 1)) \
                if callee else '?'
            if callee and callee[0].endswith('gold_check.rs') and g.where.get(callee[1]):
                text = g.where[callee[1]][2] or text  # the gold clause as written
            what = 'requires of the callee: ' + text.rstrip(',')
        else:
            what = msg
        failures.setdefault(name, []).append(what)
    if foreign:
        return None, ['Lemmas or gold definitions do not verify, so no obligation result can be '
                      'trusted:'] + foreign
    return failures, None


def fn_label(key):
    s, tr, f = key
    return '::'.join(x for x in (s, tr, f) if x)


def report(args, gold, verified, results, failures, compile_errors, notes, proofs):
    rel = lambda p: os.path.relpath(p, os.path.dirname(os.path.abspath(args.report)))
    lines = ['# Gold spec vs. verified spec', '',
             f'Generated by `compare_specs.py`. Gold spec: `{rel(args.gold)}`; verified crate: '
             f'`{rel(args.crate)}`; proofs: `{rel(args.proofs)}`.', '',
             '- **Claude ⇒ gold**: the verified contract gives everything the gold contract asks for '
             '(gold pre ⇒ Claude pre, and gold pre ∧ Claude post ⇒ gold post).',
             '- **gold ⇒ Claude**: the gold contract gives everything the verified contract promises '
             '(gold pre ∧ gold post ⇒ Claude\'s; a trait method\'s contract includes the trait '
             'declaration\'s, for traits the crate defines).',
             '- Conventions: gold definitions are copied into `gold_defs` (`closed` -> `open`; `View` -> '
             '`GoldView`)'
             + (f'; gold spec methods of inherent impls that the verified crate defines identically are the '
                f'crate\'s: ' + ', '.join(f'`{t}::{m}`' for t, m in sorted(gold.same_methods))
                if getattr(gold, 'same_methods', None) else '')
             + (f'; gold free spec functions that the verified crate defines identically (up to the paths of '
                f'the functions they call) are the crate\'s: ' + ', '.join(f'`{n}`' for _, n in sorted(gold.same_fns))
                if getattr(gold, 'same_fns', None) else '')
             + (f'; gold spec methods of inherent impls are renamed: '
                + ', '.join(f'`{t}::{m}` -> `gold_{m}`' for t, m in sorted(gold.inherent_spec)) if gold.inherent_spec else '')
             + (f'; `x@.valid()` is read as `{args.invariant}`' if args.invariant else '')
             + '; gold axioms in force: ' + (', '.join(f'`{a}`' for a in gold.axioms) or 'none')
             + ('; private fields read by copied gold definitions are `pub(crate)` in the scratch copy of the '
                'verified crate: ' + ', '.join(f'`{t}`' for t in verified.opened) if getattr(verified, 'opened', None) else '')
             + (f'; in the scratch copy, the verified crate\'s `closed` spec functions are `open(crate)` '
                f'({verified.shown[0]}), so that the comparison sees their definitions, and the private '
                f'functions compared and the private lemmas are `pub(crate)` ({len(verified.shown[1])} compared)'
                if getattr(verified, 'shown', None) else '')
             + (f'; the verified crate\'s `closed` definitions could not be opened (the scratch copy did not '
                f'compile: {verified.show_failed}), so they are compared as uninterpreted'
                if getattr(verified, 'show_failed', False) else '')
             + (f'; external specifications (of items outside the crate) are neither compared nor copied: '
                f'{len(gold.external_specs)} in the gold spec, {len(verified.external_specs)} in the verified crate'
                if gold.external_specs or verified.external_specs else '')
             + f'; cfg: features {sorted(args.features) or "none"}, pointer width {PTR_WIDTH}, {sys.byteorder} endian.',
             '- *capacity only*: the obligation fails, but holds once capacity clauses are removed.',
             '- *does not compile*: the generated obligation does not compile (for example, the two '
             'signatures differ), so the contracts were not compared; the compiler\'s message is shown.']
    if getattr(gold, 'dropped', None):
        lines += ['', 'Gold definitions left out because they do not compile next to the verified crate (an '
                  'obligation that uses one is reported as not compiling):', ''] + [
                      f'- `{n}`: {m}' for n, m in gold.dropped.values()]
    if gold.unmatched_impls or verified.unmatched_impls:
        lines += ['', 'Spec impls (`..SpecImpl`) without a verified exec function, not compared: gold: '
                  + (', '.join(gold.unmatched_impls) or 'none') + '; verified crate: '
                  + (', '.join(verified.unmatched_impls) or 'none') + '.']
    if gold.interpreted:
        lines += ['', 'Gold placeholders read in terms of the verified crate (`@interpret`, a modeling '
                  'choice, not checked):', '']
        for name, text in gold.interpreted.items():
            lines += ['```rust', text, '```']
    if gold.types:
        lines += ['', 'Gold types read as types of the verified crate (`@type`, a modeling choice, not '
                  'checked):', ''] + [f'- `{gp}` -> `{vp}`' for gp, vp in gold.types]
    if gold.extra_views:
        lines += ['', 'In gold definitions and contracts, `x@` on these types of the verified crate is read '
                  'as follows (`@view`, a modeling choice, not checked):', ''] + [
                      f'- `{p}`: `{v}` = `{e}`' for p, v, e in gold.extra_views.values()]
    if proofs['calls']:
        lines += ['', 'Calls adapted to the verified signature (`@call`, a modeling choice):', '']
        lines += [f'- `{k}`: `{v}`' for k, v in sorted(proofs['calls'].items())]
    if gold.warnings or verified.warnings:
        lines += ['', 'Warnings while reading the specs:', ''] + [f'- {w}' for w in gold.warnings + verified.warnings]
    lines.append('')
    if compile_errors is not None:
        lines += ['**The gold definitions or the proofs do not compile or verify:**', '', '```'] + \
            [e[:1500] for e in compile_errors[:10]] + ['```']
        open(args.report, 'w').write('\n'.join(lines) + '\n')
        return 2

    def status(r, name):
        if name in r.errors:
            return 'does not compile'
        return 'proved' if name not in failures else 'UNPROVED'
    rows, details, bad, noted, capacity_only = [], [], 0, set(), set()
    nfail = 0
    for r in results:
        label = fn_label(r.key)
        note = r.note + (' contract trusted (`external_body`) in the verified crate' if r.ext_body else '')
        if not r.wrappers and not r.h2a:
            rows.append(f'| `{label}` | — | — | {note.strip()} |')
            continue
        full = next((n for n, nc in r.wrappers if not nc), None)
        nocap = next((n for n, nc in r.wrappers if nc is True), None)
        given = next((n for n, nc in r.wrappers if nc == 'given'), None)
        s = status(r, full) if full else '—'
        if s == 'UNPROVED' and nocap and status(r, nocap) == 'proved':
            s = 'capacity only'
        elif s == 'UNPROVED' and given and status(r, given) == 'proved':
            s = 'needs a precondition'
        h = status(r, r.h2a) if r.h2a else '—'
        if s in ('UNPROVED', 'needs a precondition', 'does not compile') and not note_for(notes, full):
            bad += 1
        rows.append(f'| `{label}` | {s} | {h} | {note.strip()} |')
        for n in [x for x, _ in r.wrappers] + ([r.h2a] if r.h2a else []):
            if n in failures or n in r.errors:
                nfail += 1
                items = [f'- does not compile: {r.errors[n]}'] if n in r.errors else [f'- {w}' for w in failures[n]]
                details += ['', f'### `{n}`', ''] + items
                nt = note_for(notes, n)
                if n == full and s == 'capacity only':
                    capacity_only.add(n)
                    details += ['', '*Capacity only:* the capacity-free variant is proved.']
                if n == full and s == 'needs a precondition':
                    details += ['', 'With the `@given` precondition added to the gold ones, everything is proved: '
                                + '; '.join(f'`{x}`' for pat, x in proofs.get('givens', []) if fnmatch.fnmatchcase(n, pat)) + '.']
                if n == full and s == 'capacity only':
                    pass  # explained above
                elif nt:
                    noted.add(n)
                    details += ['', f'*Note (an explanation, not checked):* {nt}']

    def summary(col, label):
        counts = {}
        for row in rows:
            c = row.split('|')[col].strip()
            counts[c] = counts.get(c, 0) + 1
        return f'{label}: ' + ', '.join(f'{v} {k}' for k, v in sorted(counts.items()) if k != '—') \
            + f', {counts.get("—", 0)} not compared.'
    lines += ['| function | Claude ⇒ gold | gold ⇒ Claude | note |', '|---|---|---|---|'] + rows
    lines += ['', summary(2, 'Claude ⇒ gold'), '', summary(3, 'gold ⇒ Claude')]
    wrappers = {n for r in results for n, _ in r.wrappers} | {r.h2a for r in results if r.h2a}
    errs = {n for r in results for n in r.errors}
    unproved = set(failures) | errs
    stale = sorted(k for k in notes if (not any(fnmatch.fnmatchcase(base_name(n), k) for n in unproved)
                                        if is_pattern(k) else
                                        k not in failures and k + '__nocap' not in failures and k not in errs))
    if stale:
        lines += ['', 'Notes for obligations that are proved or do not exist: '
                  + ', '.join(f'`{k}`' + ('' if k in wrappers or is_pattern(k) else ' (does not exist)')
                              for k in stale) + '.']
    if details:
        lines += ['', f'## Obligations not proved ({nfail}: {len(capacity_only)} capacity only, '
                  f'{len(noted)} with a note, {nfail - len(capacity_only) - len(noted)} unexplained)'] + details
    open(args.report, 'w').write('\n'.join(lines) + '\n')
    print('\n'.join(l for l in lines if l.startswith(('Claude ⇒ gold:', 'gold ⇒ Claude:', 'Notes for', '## Obligations'))))
    return 1 if bad else 0


def main():
    ap = argparse.ArgumentParser(description='Compare the gold spec with the verified spec.')
    ap.add_argument('verus_fixed', help='the verified crate (its root, or a folder that contains it)')
    ap.add_argument('human_spec', help='the gold spec: a crate source tree (or a folder with one), or a .rs file')
    ap.add_argument('--proofs', default=os.path.join(HERE, 'spec_proofs.rs'))
    ap.add_argument('--report', default=os.path.join(HERE, 'spec_comparison.md'))
    ap.add_argument('--features', nargs='*', default=[], help='cargo features that are enabled')
    ap.add_argument('--invariant', default='',
                    help='gold spec function that `x@.valid()` on its argument type is read as')
    ap.add_argument('--verus-arg', action='append', default=[], help='extra argument for verus (repeatable)')
    ap.add_argument('--keep', action='store_true', help='keep the scratch crate')
    args = ap.parse_args()
    args.crate = find_root(args.verus_fixed, 'VERUS_FIXED', False)
    args.gold = find_root(args.human_spec, 'HUMAN_SPEC', True)
    gold, verified, g, results, out, crate, tmp = run(args)
    failures, compile_errors = classify(g, results, out, crate)
    proofs = read_proofs(args.proofs)
    code = report(args, gold, verified, results, failures, compile_errors, proofs['notes'], proofs)
    if compile_errors is not None:
        print('the gold definitions or the proofs do not compile or verify; see', args.report)
    if not args.keep:
        shutil.rmtree(tmp, ignore_errors=True)
    print('report:', args.report)
    sys.exit(code)


if __name__ == '__main__':
    main()