//! The assumed contracts of std's text functions (`clap_builder/src/trusted.rs`), as executable code
//! over `Vec<char>`, against std: on every text of up to five characters from a small alphabet that
//! has what the contracts distinguish (whitespace, ASCII and other letters, 1 to 4 byte characters,
//! the searched texts), and on longer pseudorandom ones.

const ALPHABET: &[char] = &['a', 'A', '{', 'n', '}', '\n', ' ', '\u{a0}', 'é', 'É', '€', '😂', '\t'];

fn texts() -> Vec<String> {
    let mut all = vec![String::new()];
    let mut last = all.clone();
    for _ in 0..4 {
        last = last
            .iter()
            .flat_map(|t| ALPHABET.iter().map(move |c| format!("{t}{c}")))
            .collect();
        all.extend(last.iter().cloned());
    }
    let mut x = 0x2545_f491_4f6c_dd1d_u64;
    for n in 0..20_000 {
        let mut t = String::new();
        for _ in 0..n % 40 {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            t.push(ALPHABET[(x % ALPHABET.len() as u64) as usize]);
        }
        all.push(t);
    }
    all
}

fn chars(s: &str) -> Vec<char> {
    s.chars().collect()
}

fn spec_replace(s: &[char], from: &[char], to: &[char]) -> Vec<char> {
    let (mut out, mut i) = (vec![], 0);
    while i < s.len() {
        if !from.is_empty() && s[i..].starts_with(from) {
            out.extend(to);
            i += from.len();
        } else {
            out.push(s[i]);
            i += 1;
        }
    }
    out
}

fn spec_trim_start(mut s: &[char]) -> &[char] {
    while s.first().is_some_and(|c| c.is_whitespace()) {
        s = &s[1..];
    }
    s
}

fn spec_trim_end(mut s: &[char]) -> &[char] {
    while s.last().is_some_and(|c| c.is_whitespace()) {
        s = &s[..s.len() - 1];
    }
    s
}

fn spec_to_ascii_lowercase(s: &[char]) -> Vec<char> {
    s.iter().map(char::to_ascii_lowercase).collect()
}

#[test]
fn replace() {
    for t in texts() {
        let s = chars(&t);
        for to in ["\n", "", "\n  ", "{n}"] {
            assert_eq!(chars(&t.replace("{n}", to)), spec_replace(&s, &['{', 'n', '}'], &chars(to)));
            assert_eq!(chars(&t.replace("aa", to)), spec_replace(&s, &['a', 'a'], &chars(to)));
            assert_eq!(chars(&t.replace('\n', to)), spec_replace(&s, &['\n'], &chars(to)));
        }
    }
}

#[test]
fn find() {
    for t in texts() {
        let s = chars(&t);
        for c in ['\n', 'é'] {
            let expected = s.iter().position(|x| *x == c).map(|i| s[..i].iter().collect::<String>().len());
            assert_eq!(t.find(c), expected);
        }
    }
}

#[test]
fn trim() {
    for t in texts() {
        let s = chars(&t);
        assert_eq!(chars(t.trim_end()), spec_trim_end(&s));
        assert_eq!(chars(t.trim()), spec_trim_end(spec_trim_start(&s)));
    }
}

#[test]
fn ascii_case() {
    let texts = texts();
    for t in &texts {
        assert_eq!(chars(&t.to_ascii_lowercase()), spec_to_ascii_lowercase(&chars(t)));
    }
    for (a, b) in texts.iter().zip(texts.iter().skip(1)).chain(texts.iter().zip(&texts)) {
        let same = spec_to_ascii_lowercase(&chars(a)) == spec_to_ascii_lowercase(&chars(b));
        assert_eq!(a.eq_ignore_ascii_case(b), same);
        assert!(a.eq_ignore_ascii_case(&a.to_ascii_uppercase()));
    }
}

#[test]
fn insert_repeat_to_string() {
    for t in texts() {
        let mut s = t.clone();
        s.insert_str(0, "é\n");
        assert_eq!(s, ["é\n", &t].concat());
        assert_eq!(t.repeat(3), [t.as_str(); 3].concat());
        assert_eq!(t.repeat(0), "");
    }
    for c in ALPHABET {
        assert_eq!(chars(&c.to_string()), [*c]);
    }
}

#[test]
fn saturating() {
    for x in [i64::MIN, i64::MIN + 1, -1, 0, 1, i64::MAX - 1, i64::MAX] {
        for y in [i64::MIN, -1, 0, 1, i64::MAX] {
            let clamp = |v: i128| v.clamp(i64::MIN.into(), i64::MAX.into()) as i64;
            assert_eq!(x.saturating_add(y), clamp(i128::from(x) + i128::from(y)));
            assert_eq!(x.saturating_sub(y), clamp(i128::from(x) - i128::from(y)));
        }
    }
}
