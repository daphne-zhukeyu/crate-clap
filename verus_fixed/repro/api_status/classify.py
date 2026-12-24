"""Classify every public function of clap_builder: verified (with a specification, or for
absence of panics only), trusted, or not verified.

Inputs:
  1. the public API inventory (TSV from rustdoc JSON: path, kind, impl, name, file:line), made by
     inventory.py from `cargo rustdoc -p clap_builder ... -- -Z unstable-options --output-format json`;
  2. `cargo verus focus ... -- --output-json` (its "func-details" names every function Verus
     processed), used to cross-check the source-based classification of inherent methods.

The status is read from the annotated source:
  * a function in a `#[verus_verify]` impl/trait (or inside `verus!`) is verified, unless it is
    marked external; it "has a spec" if it carries `requires`/`ensures`;
  * a derived impl on a `#[verus_verify]` type is verified as Verus treats that derive
    (Clone/PartialEq/Eq/Copy/Debug: verified as-is; Default/Hash/Ord/PartialOrd: ignored) unless
    the type opts out with `external_derive(Trait)`;
  * a function with an `assume_specification` in src/trusted.rs is trusted;
  * everything else is not verified.

Usage: classify.py <inventory.tsv> <verus-output.json> <crate dir>  > table.tsv
"""
import json, re, sys, os

inv_path, json_path, crate = sys.argv[1:4]

def tokenize_blocks(text):
    """Return a list of blocks (open, close, header) for every `{ ... }`, skipping comments,
    strings and char literals. `header` is the text between the previous `;`/`{`/`}` and `{`."""
    blocks, stack = [], []
    i, n = 0, len(text)
    last_boundary = brackets = 0
    while i < n:
        c = text[i]
        if text.startswith('//', i):
            j = text.find('\n', i)
            i = n if j < 0 else j
            continue
        if text.startswith('/*', i):
            depth, i = 1, i + 2
            while i < n and depth:
                if text.startswith('/*', i): depth += 1; i += 2
                elif text.startswith('*/', i): depth -= 1; i += 2
                else: i += 1
            continue
        if c == 'r' and re.match(r'r#*"', text[i:i + 10]) and (i == 0 or not (text[i - 1].isalnum() or text[i - 1] == '_')):
            m = re.match(r'r(#*)"', text[i:])
            end = text.find('"' + m.group(1), i + len(m.group(0)))
            i = end + 1 + len(m.group(1))
            continue
        if c == '"':
            i += 1
            while i < n and text[i] != '"':
                i += 2 if text[i] == '\\' else 1
            i += 1
            continue
        if c == "'":
            m = re.match(r"'(\\.|[^\\'])'|'\\u\{[0-9a-fA-F]+\}'", text[i:])
            if m:
                i += len(m.group(0))
                continue
            i += 1  # lifetime
            continue
        if c == '{':
            stack.append((i, text[last_boundary:i]))
            last_boundary = i + 1
        elif c == '}':
            if stack:
                o, h = stack.pop()
                blocks.append((o, i, h))
            last_boundary = i + 1
        elif c in '[]':
            brackets += 1 if c == '[' else -1
        elif c == ';' and brackets <= 0:  # (not the `;` of an array type: `impl From<[P; N]> for ..`)
            last_boundary = i + 1
        i += 1
    return blocks

files = {}
def load(path):
    if path not in files:
        text = open(os.path.join(crate, path)).read()
        starts = [0]
        for k, ch in enumerate(text):
            if ch == '\n':
                starts.append(k + 1)
        files[path] = (text, starts, tokenize_blocks(text))
    return files[path]

def ancestors(blocks, pos):
    return sorted([b for b in blocks if b[0] < pos < b[1]], key=lambda b: b[0])

def clean_header(h):
    # drop doc comments / comments from a header (they may mention attributes)
    return '\n'.join(l for l in h.split('\n') if not l.strip().startswith('//'))

# assume_specification targets in trusted.rs
trusted_text = open(os.path.join(crate, 'src/trusted.rs')).read()
assumed = re.findall(r'assume_specification\s*(?:<[^\[]*>)?\s*\[\s*([^\]]+?)\s*\]', trusted_text)
assumed = [re.sub(r'\s+', ' ', a) for a in assumed]

def trusted_match(path, impl, name):
    ty = path.split('::')[-1]
    trait = None
    m = re.match(r'impl (\w+)(?:<[^>]*>)? for ', impl)
    if m:
        trait = m.group(1)
    for a in assumed:
        if not a.endswith('::' + name):
            continue
        if trait and re.search(r'<\s*[\w:]*\b%s\b[^>]*\bas\b[^>]*\b%s\b' % (re.escape(ty), re.escape(trait)), a):
            return a
        if not trait and re.search(r'\b%s\s*::\s*%s$' % (re.escape(ty), re.escape(name)), a):
            return a
    return None


def norm_ty(t):
    t = re.sub(r"'\w+\s*", '', t)          # lifetimes
    t = re.sub(r'\b(crate|self|super)::(\w+::)*', '', t)
    t = re.sub(r'\b(std|core|alloc)::(\w+::)*', '', t)
    return re.sub(r'\s+', '', t)

def spec_impl_for(text, owner):
    """A vstd `<Trait>SpecImpl` impl in the same file for the same trait arguments and Self
    type (it gives the trait method its specification, e.g. `from_spec`, `eq_spec`)."""
    h = ' '.join(l.strip() for l in owner.split('\n') if not l.strip().startswith('#'))
    m = re.search(r'\bimpl\b\s*(<.*?>)?\s*([\w:]+?)(<.*>)?\s+for\s+(.+?)\s*(where\b.*)?$', h)
    if not m:
        return None
    trait = m.group(2).split('::')[-1]
    selfty = norm_ty(m.group(4))
    args = re.sub(r'\bSelf\b', selfty, norm_ty(m.group(3) or ''))
    for sm in re.finditer(r'impl\b\s*(<[^{]*?>)?\s*([\w:]*?)(\w+)SpecImpl(<[^{]*?>)?\s+for\s+([^{]+?)\s*\{', text):
        if sm.group(3) != trait:
            continue
        sargs = norm_ty(sm.group(4) or '')
        if trait in ('PartialEq',) and sargs in ('', '<' + selfty + '>'):
            sargs_eq = args in ('', '<' + selfty + '>')
        else:
            sargs_eq = sargs == args
        if sargs_eq and norm_ty(sm.group(5)) == selfty:
            return '%sSpecImpl%s for %s' % (trait, sm.group(4) or '', sm.group(5).strip())
    return None

def parse_impl_header(owner):
    h = ' '.join(l.strip() for l in owner.split('\n') if not l.strip().startswith('#'))
    m = re.search(r'\bimpl\b\s*(<.*?>)?\s*([\w:]+?)(<.*>)?\s+for\s+(.+?)\s*(where\b.*)?$', h)
    if m:
        selfty = norm_ty(m.group(4))
        return m.group(2).split('::')[-1], re.sub(r'\bSelf\b', selfty, norm_ty(m.group(3) or '')), selfty
    m = re.search(r'\bimpl\b\s*(<.*?>)?\s*(.+?)\s*(where\b.*)?$', h)
    return (None, '', norm_ty(m.group(2))) if m else None

def trusted_exact(owner, name):
    p = parse_impl_header(owner) if owner else None
    if not p:
        return None
    trait, args, selfty = p
    selfbase = re.sub(r'<.*', '', selfty)
    for a in assumed:
        an = norm_ty(a)
        if trait:
            m = re.match(r'<(.+?)as(\w+)(<.*>)?>::(\w+)$', an)
            if m and m.group(2) == trait and m.group(4) == name and m.group(1) == selfty \
                    and re.sub(r',>', '>', m.group(3) or '') == args:
                return a
        else:
            if an == '%s::%s' % (selfbase, name):
                return a
    return None

DERIVE_ACTION = {'Clone': 'verified', 'PartialEq': 'verified', 'Eq': 'verified', 'Copy': 'verified',
                 'Debug': 'verified', 'Default': 'ignored', 'Hash': 'ignored', 'Ord': 'ignored',
                 'PartialOrd': 'ignored'}

def classify(path, kind, impl, name, loc):
    f, line = loc.split(':')
    f = f.replace('clap_builder/', '', 1)
    line = int(line)
    text, starts, blocks = load(f)
    pos0 = starts[line - 1]
    t = trusted_match(path, impl, name)
    # derived impl? the inventory points at the type definition
    first_line = text[pos0:text.find('\n', pos0)]
    m_fn = re.compile(r'\bfn\s+%s\b' % re.escape(name)).search(text, pos0)
    is_type_line = re.match(r'\s*(#\[|pub|struct|enum)', first_line) and re.search(r'\b(struct|enum)\b|#\[derive', first_line)
    m_derive_trait = re.match(r'impl (\w+)', impl)
    if is_type_line and m_derive_trait:
        trait = m_derive_trait.group(1)
        # attributes above (and on) the type line
        k = line - 1
        attrs = []
        while k >= 0:
            l = text[starts[k]:text.find('\n', starts[k])]
            attrs.append(l)
            if re.search(r'\b(struct|enum)\b', l) and k != line - 1:
                break
            if k < line - 1 and not l.strip().startswith(('#', '//')):
                break
            k -= 1
        # and below, up to the type keyword
        k = line
        while k < len(starts) and not re.search(r'\b(struct|enum)\b', attrs[0] if k == line else ''):
            l = text[starts[k - 1]:text.find('\n', starts[k - 1])]
            attrs.append(l)
            if re.search(r'\b(struct|enum)\b', l):
                break
            k += 1
        a = '\n'.join(attrs)
        derives = re.findall(r'#\[derive\(([^)]*)\)\]', a)
        derived = any(trait in [x.strip() for x in d.split(',')] for d in derives)
        if derived:
            vv = '#[verus_verify' in a
            if t:
                return 'trusted', 'assume_specification[%s]' % t
            if not vv:
                return 'unverified', 'derived %s on a type without #[verus_verify]' % trait
            if 'external_derive(%s)' % trait in a:
                return 'unverified', 'derived %s excluded with external_derive(%s)' % (trait, trait)
            act = DERIVE_ACTION.get(trait, 'verified')
            if act == 'ignored':
                return 'unverified', 'derived %s: Verus ignores this derive' % trait
            return 'verified-nospec', 'derived %s, verified as-is by Verus' % trait
    if not m_fn:
        return ('trusted', 'assume_specification[%s]' % t) if t else ('unverified', 'fn not found in source')
    fpos = m_fn.start()
    anc = ancestors(blocks, fpos)
    # the function's own attributes: text from the previous boundary to `fn`
    # (from the end of the previous sibling item; braces inside attributes, e.g. a struct
    # literal in a `#[verus_spec]`, are not items)
    own_start = max([b[0] for b in anc] + [0])
    item_kw = re.compile(r'\b(fn|impl|struct|enum|trait|mod|union)\b|verus!')
    siblings = [b for b in blocks if own_start < b[0] and b[1] < fpos
                and len(ancestors(blocks, b[0])) == len(anc) and item_kw.search(clean_header(b[2]))]
    if siblings:
        own_start = max(b[1] for b in siblings)
    k = max(text.rfind(';', own_start, fpos), own_start)
    own = clean_header(text[k + 1:fpos])
    # signature up to the body
    body = [b for b in blocks if b[0] > fpos]
    body_open = min(b[0] for b in body) if body else fpos
    sig = text[fpos:body_open]
    in_verus = any('verus!' in clean_header(b[2]) for b in anc)
    owner = None
    for b in reversed(anc):
        h = clean_header(b[2])
        if re.search(r'(^|\s)(unsafe\s+)?(impl|trait)\b', h):
            owner = h
            break
    owner_vv = owner is not None and re.search(r'#\[verus_verify(\]|\()', owner) is not None
    t = trusted_exact(owner, name)
    if 'external_body' in own:
        return 'trusted', 'external_body'
    if re.search(r'#\[verifier::external\]|verus_verify\(external\)', own):
        return 'unverified', '#[verifier::external]'
    if t and not (owner_vv or in_verus):
        return 'trusted', 'assume_specification[%s]' % t
    if owner_vv or in_verus:
        has_spec = bool(re.search(r'\b(ensures|requires)\b', own + sig))
        how = 'verus!' if in_verus else '#[verus_verify] impl'
        if not has_spec and owner is not None:
            si = spec_impl_for(text, owner)
            if si:
                return 'verified-spec', how + '; spec: ' + si
        return ('verified-spec' if has_spec else 'verified-nospec'), how
    if t:
        return 'trusted', 'assume_specification[%s]' % t
    return 'unverified', 'in an impl without #[verus_verify]' if owner is not None else 'not in an impl'

# reasons for the functions that are not verified
rules = []
for l in open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'reasons.tsv')):
    if l.startswith('#') or not l.strip():
        continue
    fr, ir, nr, why = l.rstrip('\n').split('\t')
    rules.append((re.compile(fr), re.compile(ir), re.compile(nr), why))

def reason(loc, impl, name):
    f = loc.split(':')[0].replace('clap_builder/src/', '')
    for fr, ir, nr, why in rules:
        if fr.fullmatch(f) and ir.fullmatch(impl) and nr.fullmatch(name):
            return why
    return 'NO REASON GIVEN'

func_details = json.load(open(json_path))['func-details']
known = set(func_details)

rows = []
for l in open(inv_path):
    path, kind, impl, name, loc = l.rstrip('\n').split('\t')
    st, why = classify(path, kind, impl, name, loc)
    # cross-check inherent methods against Verus's own list
    check = ''
    if kind == 'method' and impl.startswith('impl ') and ' for ' not in impl:
        f = loc.split(':')[0].replace('clap_builder/src/', '').replace('.rs', '').replace('/mod', '')
        ty = impl.split()[1].split('<')[0]
        key = 'clap_builder::%s::%s::%s' % (f.replace('/', '::'), ty, name)
        in_verus = key in known
        verified = st.startswith('verified')
        check = 'ok' if in_verus == verified else ('MISMATCH (verus knows %s)' % key if in_verus else 'MISMATCH (verus does not know %s)' % key)
    if st == 'unverified':
        why = why + '; ' + reason(loc, impl, name)
    rows.append((path, kind, impl, name, loc, st, why, check))

w = sys.stdout
w.write('path\tkind\timpl\tname\tlocation\tstatus\tevidence (and, if not verified, why)\tverus-json-check\n')
for r in rows:
    w.write('\t'.join(r) + '\n')
