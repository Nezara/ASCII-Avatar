//! Turns written text into the words a person would say: markdown, numbers, times, money, units and acronyms. A straight port of words.js.
use crate::re::{re, swap};

const ONES: [&str; 20] = ["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen"];
const TENS: [&str; 10] = ["", " ", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"];
const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const UNITS: &[(&str, &str)] = &[("km", "kilometres"), ("cm", "centimetres"), ("mm", "millimetres"), ("kg", "kilograms"), ("ml", "millilitres"), ("ms", "milliseconds"), ("px", "pixels"), ("gb", "gigabytes"), ("mb", "megabytes"), ("kb", "kilobytes"), ("tb", "terabytes"), ("hz", "hertz"), ("khz", "kilohertz"), ("mhz", "megahertz"), ("ghz", "gigahertz"), ("fps", "frames per second"), ("mph", "miles per hour"), ("min", "minutes"), ("mins", "minutes"), ("hrs", "hours"), ("sec", "seconds"), ("secs", "seconds"), ("ft", "feet"), ("lb", "pounds"), ("oz", "ounces"), ("x", "times"), ("s", "seconds"), ("m", "metres")];
const NAMES: &[(&str, &str, &str)] = &[(r"\bGitHub\b", "", "Git Hub"), (r"\bKittenTTS\b", "", "Kitten T T S"), (r"\bJSON\b", "", "Jason"), (r"\bASCII\b", "", "ass-key"), (r"\bWebGL\b", "", "web G L"), (r"\bWebGPU\b", "", "web G P U"), (r"\bGIFs\b", "", "gifs"), (r"\bJPE?Gs?\b", "", "jay peg"), (r"\bREADME\b", "", "read me"), (r"\bnpm\b", "", "N P M"), (r"\bvs\.?(?=\s)", "i", "versus"), (r"\be\.g\.,?", "i", "for example,"), (r"\bi\.e\.,?", "i", "that is,"), (r"\betc\.?(?=\s+[a-z])", "i", "etcetera"), (r"\betc\.", "i", "etcetera."), (r"\baka\b", "i", "also known as")];
const SPELL: &str = r"\b(?:APIs?|URLs?|UIs?|UX|CPUs?|GPUs?|RAM|HTML|CSS|SQL|PDFs?|CSVs?|TTS|LLMs?|AI|IDs?|FAQs?|SDKs?|HTTPS?|USB|PNGs?|SVGs?|XML|YAML|CLI|IDE|SSH|DNS|VPN|OS|iOS|PRs?|CI|CDN|UTC|USA?|UK|EU|TV|DIY|FYI|OK)\b";

fn letters(b: &str) -> String { b.chars().map(|c| if c == 'A' { "ay".into() } else { c.to_string() }).collect::<Vec<_>>().join(" ") }
pub fn number(n: u64) -> String {
    if n < 20 { return ONES[n as usize].into(); } if n < 100 { return format!("{}{}", TENS[n as usize / 10], if n % 10 > 0 { format!("-{}", ONES[n as usize % 10]) } else { String::new() }); }
    if n < 1000 { return format!("{} hundred{}", ONES[n as usize / 100], if n % 100 > 0 { format!(" and {}", number(n % 100)) } else { String::new() }); }
    for (v, w) in [(1_000_000_000_000, "trillion"), (1_000_000_000, "billion"), (1_000_000, "million"), (1000, "thousand")] { if n >= v { let r = n % v; return format!("{} {w}{}", number(n / v), if r > 0 { format!("{}{}", if r < 100 { " and " } else { ", " }, number(r)) } else { String::new() }); } } n.to_string()
}
fn ordinal(n: u64) -> String { let s = number(n); let k = s.rfind(|c: char| !c.is_ascii_lowercase()).map_or(0, |i| i + 1); let (a, w) = s.split_at(k);
    format!("{a}{}", match w { "one" => "first".into(), "two" => "second".into(), "three" => "third".into(), "five" => "fifth".into(), "eight" => "eighth".into(), "nine" => "ninth".into(), "twelve" => "twelfth".into(), _ => if let Some(w) = w.strip_suffix('y') { format!("{w}ieth") } else { format!("{w}th") } }) }
fn year(y: u64) -> String { if (2000..2010).contains(&y) || y % 1000 == 0 { number(y) } else if (1100..2100).contains(&y) { format!("{} {}", number(y / 100), if y % 100 == 0 { "hundred".into() } else if y % 100 < 10 { format!("oh {}", number(y % 100)) } else { number(y % 100) }) } else { number(y) } }
fn digits(s: &str) -> String { s.chars().filter_map(|c| c.to_digit(10)).map(|d| ONES[d as usize]).collect::<Vec<_>>().join(" ") }
fn int(s: &str) -> u64 { s.parse().unwrap_or(0) }
fn value(t: &str) -> String { let t = t.replace(',', ""); let (a, b) = t.split_once('.').unwrap_or((&t, "")); let b = b.split('.').next().unwrap_or(""); format!("{}{}", if a.len() > 15 { digits(a) } else { number(int(a)) }, if b.is_empty() { String::new() } else { format!(" point {}", digits(b)) }) }
fn mag(g: &str) -> &'static str { match g.to_ascii_lowercase().as_str() { "k" => "thousand", "m" => "million", "b" => "billion", _ => "trillion" } }
fn unit(u: &str) -> &'static str { let u = u.to_ascii_lowercase(); UNITS.iter().find(|x| x.0 == u).map_or("", |x| x.1) }

/// the usual forms of letters and digits that only look different (full width, ligatures, superscripts), as JavaScript's normalize('NFKC')
pub fn plain(s: &str) -> String {
    if s.is_ascii() { return s.into(); } use windows_sys::Win32::Globalization::{NormalizationKC, NormalizeString}; let w: Vec<u16> = s.encode_utf16().collect();
    unsafe { let n = NormalizeString(NormalizationKC, w.as_ptr(), w.len() as i32, std::ptr::null_mut(), 0); if n <= 0 { return s.into(); } let mut o = vec![0u16; n as usize]; let n = NormalizeString(NormalizationKC, w.as_ptr(), w.len() as i32, o.as_mut_ptr(), n); if n <= 0 { s.into() } else { String::from_utf16_lossy(&o[..n as usize]) } }
}

pub fn spoken(text: &str) -> String {
    let mut s = format!(" {}\n", plain(text)); macro_rules! to { ($p:expr, $f:expr, $t:expr) => { s = swap(&s, $p, $f, $t); }; } macro_rules! by { ($p:expr, $f:expr, $g:expr) => { s = re($p, $f).sub(&s, $g); }; }
    to!(r"```[\s\S]*?(```|$)", "", "\nI've left out some code here.\n"); to!(r"<[^>\n]{1,200}>", "", " "); to!(r"!\[[^\]]*\]\([^)]*\)", "", " "); to!(r"\[([^\]]+)\]\([^)]*\)", "", "$1"); to!(r"https?:\/\/\S+|www\.\S+", "", "a link"); to!(r"\b[\w.+-]+@[\w-]+\.[\w.]+\b", "", "an email address");
    to!(r"^[ \t]*\|[ \t:|-]{3,}\|?[ \t]*$|^[ \t]*[-*_]{3,}[ \t]*$", "m", ""); by!(r"^[ \t]*\|(.*)\|[ \t]*$", "m", |c| c.get(1).split('|').map(str::trim).filter(|x| !x.is_empty()).collect::<Vec<_>>().join(", "));      // tables read as lists
    to!("[’‘]", "", "'"); to!("[“”]", "", "\""); to!(r"^\s*(?:#{1,6}|>|[-*+•])\s+", "m", ""); by!(r"^\s*(\d+)[.)]\s+", "m", |c| format!("{}, ", ordinal(int(&c.get(1))))); to!(r"(\*\*|__|`|~~)", "", ""); to!(r"(^|[\s(])[*_](\S[^*_\n]*)[*_]", "", "$1$2");
    to!(r"[:;,][ \t]*\n", "", ".\n"); to!(r"([^\s.!?…])[ \t]*\n", "", "$1.\n"); to!(r"\p{Extended_Pictographic}|[\u200d\ufe0f]", "", ""); to!(r"\s*[—–]\s*(?=\D)", "", " — "); to!(r"\s-\s", "", " — "); to!(r"\.{3,}", "", "…");
    by!(r"\b((?:[A-Z]\.){2,})(\s+(?=[A-Z])|\s*$)?", "m", |c| format!("{}{}", c.get(1).replace('.', ""), if c.has(2) { format!(".{}", c.get(2)) } else { String::new() }));
    for (a, f, b) in NAMES { to!(a, f, b); }
    to!(r"\b(I|you|we|they|to|who|people|will|would|could|can|'ll|don't|didn't) live\b", "i", "$1 liv"); to!(r"\b(have|has|had|'ve|already|was|were|been|be|just|is|are) read\b", "i", "$1 red");
    by!(SPELL, "", |c| { let w = c.get(0); let p = w.ends_with(|c: char| c.is_ascii_lowercase()) && w != "iOS"; let b = if p { &w[..w.len() - 1] } else { &w }; format!("{}{}", match b { "RAM" => "ram".into(), "YAML" => "yammel".into(), "iOS" => "eye O S".into(), "OK" => "okay".into(), "FAQ" => "F ay Q".into(), _ => letters(b) }, if p { "'s" } else { "" }) });
    by!(r"\b(\d{4})-(\d\d)-(\d\d)\b", "", |c| { let o = int(&c.get(2)) as usize; if (1..=12).contains(&o) { format!("{} {}, {}", MONTHS[o - 1], ordinal(int(&c.get(3))), year(int(&c.get(1)))) } else { c.get(0) } }); by!(&format!(r"\b({}) (\d{{1,2}})(?!\d|:)", MONTHS.join("|")), "", |c| format!("{} {}", c.get(1), ordinal(int(&c.get(2)))));
    by!(r"\b(\d{1,2}):(\d\d)(?:\s*([ap])\.?m\b\.?)?", "i", |c| { let (h, i, p) = (int(&c.get(1)), int(&c.get(2)), c.get(3)); if h > 23 || i > 59 { return c.get(0); } let hour = if !p.is_empty() || h <= 12 { if h == 0 { 12 } else { h } } else { h - 12 }; format!("{}{}{}", number(hour), if i > 0 { format!("{}{}", if i < 10 { " oh " } else { " " }, number(i)) } else if p.is_empty() { " o'clock".into() } else { String::new() }, if p.is_empty() { String::new() } else { format!(" {} M", letters(&p.to_uppercase())) }) });
    by!(r"\b(\d{1,2})\s?([ap])\.?m\b\.?", "i", |c| format!("{} {} M", number(int(&c.get(1))), letters(&c.get(2).to_uppercase())));
    by!(r"([$£€])\s?(\d[\d,]*(?:\.\d+)?)(?:\s?([kmbt])\b)?", "i", |c| { let m = c.get(1); let w = match m.as_str() { "$" => "dollar", "£" => "pound", _ => "euro" }; let a = c.get(2); if c.has(3) { return format!("{} {} {w}s", value(&a), mag(&c.get(3))); } let a = a.replace(',', ""); let (d, e) = a.split_once('.').unwrap_or((&a, "")); let d = int(d); let cents = int(&format!("{e}0").chars().take(2).collect::<String>()); format!("{} {w}{}{}", number(d), if d == 1 { "" } else { "s" }, if int(e) > 0 { format!(" and {} {}", number(cents), if m == "£" { "pence" } else { "cents" }) } else { String::new() }) });
    by!(r"\b[vV]?(\d+)\.(\d+)\.(\d+)\b", "", |c| (1..4).map(|i| number(int(&c.get(i)))).collect::<Vec<_>>().join(" point ")); to!(r"\b1\/2\b", "", "a half"); to!(r"\b1\/4\b", "", "a quarter"); to!(r"\b3\/4\b", "", "three quarters"); by!(r"\b(\d+)\/(\d+)\b", "", |c| format!("{} out of {}", number(int(&c.get(1))), number(int(&c.get(2)))));
    to!(r"(\d)\s?[-–—]\s?(?=\d)", "", "$1 to "); to!(r"(\d)\s?[×x]\s?(?=\d)", "", "$1 by "); by!(r"(-?\d[\d.]*)\s?°\s?([CF])?", "", |c| format!("{} degrees{}", c.get(1), match c.get(2).as_str() { "C" => " Celsius", "F" => " Fahrenheit", _ => "" }));
    by!(r"\b(\d[\d,]*(?:\.\d+)?)\s?(km|cm|mm|kg|ml|ms|px|gb|mb|kb|tb|k?hz|mhz|ghz|fps|mph|mins?|hrs|secs?|ft|lb|oz|x|s|m)\b", "i", |c| { let (n, u) = (c.get(1), c.get(2).to_lowercase()); let w = unit(&u); format!("{} {}", value(&n), if n == "1" && !["fps", "mph", "x"].contains(&u.as_str()) { w.strip_suffix('s').unwrap_or(w) } else { w }) }); by!(r"\b(\d[\d,]*(?:\.\d+)?)\s?([KMB])\b", "", |c| format!("{} {}", value(&c.get(1)), mag(&c.get(2))));
    by!(r"\b(\d+)(?:st|nd|rd|th)\b", "", |c| ordinal(int(&c.get(1)))); to!(r"(^|[\s(])[-−](?=\d)", "", "$1minus "); to!(r"#(?=\d)", "", "number "); by!(r"\b(\d{4})\b(?!,\d)", "", |c| { let y = int(&c.get(1)); if (1100..2100).contains(&y) { year(y) } else { c.get(0) } }); by!(r"\d[\d,]*\.?\d*", "", |c| { let m = c.get(0); match m.chars().last() { Some(d @ ('.' | ',')) => format!("{}{d}", value(&m[..m.len() - 1])), _ => value(&m) } });
    for (a, b) in [("%", " percent"), ("&", " and "), ("+", " plus "), ("=", " equals "), ("×", " times "), ("→", ", then "), (">", ", then "), ("<", " less than "), ("~", " about "), ("@", " at ")] { s = s.replace(a, b); }
    to!(r"(\w)\.(?=[a-z]{2})", "", "$1 dot "); to!(r"(\w)[/\\_](?=\w)", "", "$1 "); to!(r"[\\^{}[\]|*_#`~<>/]", "", " "); to!(r":(?=\s)", "", ","); to!(r"\(\s*", "", ", "); to!(r"\s*\)", "", ","); to!(r",\s*(?=[.,!?;:])", "", ""); to!(r"\s+([.,!?;…])", "", "$1"); to!(r"([.!?…])\s*(?:[.,]\s*)+", "", "$1 ");
    to!(r"(^\s*|[.!?…]\s+|\n)(Okay|Alright|All right|Right|Well|Now|Yes|No|Actually|First|Next|Then|Finally|Of course|Don't worry)\s+(?=\p{L})", "", "$1$2, "); by!(r"((?:[^\s,;:.!?…—]+ ){5,})(but|so|because|although|which|while|unless|then) (?=(?:[^\s,;:.!?…—]+[ ,.!?]){3})", "", |c| format!("{}, {} ", c.get(1).trim_end(), c.get(2))); to!(r", (so) that\b", "", " $1 that");
    to!(r"[ \t]+", "", " "); to!(r"\s*\n\s*", "", "\n"); s.trim().into()
}

/// where a sentence ends inside a line: white space after . ! ? or …, closing quotes and brackets allowed between
fn sentences(line: &str) -> Vec<String> { let c: Vec<char> = line.chars().collect(); let (mut o, mut from, mut i) = (vec![], 0, 0); while i < c.len() { if c[i].is_whitespace() { let mut j = i; while c[i..].iter().take(j - i + 1).count() == j - i + 1 && j < c.len() && c[j].is_whitespace() { j += 1; } let mut k = i; while k > 0 && matches!(c[k - 1], '"' | '\'' | ')') { k -= 1; } if k > 0 && matches!(c[k - 1], '.' | '!' | '?' | '…') { o.push(c[from..i].iter().collect()); from = j; } i = j; } else { i += 1; } } o.push(c[from..].iter().collect()); o }
fn last_at(c: &[char], what: &str, max: usize) -> Option<usize> { let w: Vec<char> = what.chars().collect(); (0..=max.min(c.len().saturating_sub(w.len()))).rev().find(|i| c[*i..].starts_with(&w)) }
/// Sentences, joined or cut so each piece is short enough to start quickly.
pub fn pieces(text: &str) -> Vec<String> { cut(&spoken(text)) }
/// the same, for text that has been through `spoken` already, with whether each piece starts a new line
pub fn cut(said: &str) -> Vec<String> {
    let mut out: Vec<String> = vec![]; for line in said.split('\n') { let mut hold = String::new(); for p in sentences(line) { if !hold.is_empty() { hold.push(' '); } hold += &p; if re(r"(?:^|\s)(?:Mr|Mrs|Ms|Dr|St|Prof|No|Inc|Ltd|[A-Z])\.$", "").test(&hold) { continue; } out.push(std::mem::take(&mut hold)); } if !hold.is_empty() { out.push(hold); } }
    let mut cut = vec![]; for p in out { let mut p: Vec<char> = p.chars().collect(); while p.len() > 190 { let mut k = [", ", "; ", " — "].iter().filter_map(|w| last_at(&p, w, 170)).max().unwrap_or(0); if k < 60 { k = last_at(&p, " ", 170).unwrap_or(0); } if k < 1 { k = 170; } cut.push(p[..k + 1].iter().collect::<String>().trim().to_string()); p = p[k + 1..].iter().collect::<String>().trim().chars().collect(); } if p.iter().any(|c| c.is_alphabetic()) { cut.push(p.into_iter().collect()); } } cut
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn numbers_and_dates() { assert_eq!(number(1234), "one thousand, two hundred and thirty-four"); assert_eq!(ordinal(21), "twenty-first"); assert_eq!(year(2026), "twenty twenty-six"); assert_eq!(spoken("It took 3.5s and cost $4.50."), "It took three point five seconds and cost four dollars and fifty cents."); }
    #[test]
    fn sentences_split() { assert_eq!(pieces("All done. Two tests failed! \"Really?\" Yes."), ["All done.", "Two tests failed!", "\"Really?\"", "Yes."]); }
}
