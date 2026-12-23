//! Mineral formula parser — converts chemical formula strings like `"CaCO₃"`,
//! `"Mg₃Si₄O₁₀(OH)₂"`, or `"CaSO4·2H2O"` into element-count pairs.

use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::collections::BTreeMap;

/// Maximum nesting depth of `(…)` / `[…]` groups. Deeper input is rejected
/// rather than recursed into, so hostile input cannot exhaust the stack.
const MAX_GROUP_DEPTH: usize = 16;

/// The 118 element symbols (IUPAC 2016).
const ELEMENT_SYMBOLS: [&str; 118] = [
    "H", "He", "Li", "Be", "B", "C", "N", "O", "F", "Ne", "Na", "Mg", "Al", "Si", "P", "S", "Cl",
    "Ar", "K", "Ca", "Sc", "Ti", "V", "Cr", "Mn", "Fe", "Co", "Ni", "Cu", "Zn", "Ga", "Ge", "As",
    "Se", "Br", "Kr", "Rb", "Sr", "Y", "Zr", "Nb", "Mo", "Tc", "Ru", "Rh", "Pd", "Ag", "Cd", "In",
    "Sn", "Sb", "Te", "I", "Xe", "Cs", "Ba", "La", "Ce", "Pr", "Nd", "Pm", "Sm", "Eu", "Gd", "Tb",
    "Dy", "Ho", "Er", "Tm", "Yb", "Lu", "Hf", "Ta", "W", "Re", "Os", "Ir", "Pt", "Au", "Hg", "Tl",
    "Pb", "Bi", "Po", "At", "Rn", "Fr", "Ra", "Ac", "Th", "Pa", "U", "Np", "Pu", "Am", "Cm", "Bk",
    "Cf", "Es", "Fm", "Md", "No", "Lr", "Rf", "Db", "Sg", "Bh", "Hs", "Mt", "Ds", "Rg", "Cn", "Nh",
    "Fl", "Mc", "Lv", "Ts", "Og",
];

/// `VALID_SYMBOL[first - b'A'][0]` is true when the one-letter symbol exists;
/// `[first - b'A'][second - b'a' + 1]` for two-letter symbols.
const VALID_SYMBOL: [[bool; 27]; 26] = build_symbol_table();

const fn build_symbol_table() -> [[bool; 27]; 26] {
    let mut table = [[false; 27]; 26];
    let mut i = 0;
    while i < ELEMENT_SYMBOLS.len() {
        let b = ELEMENT_SYMBOLS[i].as_bytes();
        let row = (b[0] - b'A') as usize;
        let col = if b.len() > 1 {
            (b[1] - b'a') as usize + 1
        } else {
            0
        };
        table[row][col] = true;
        i += 1;
    }
    table
}

/// Parsed mineral formula: a map of element symbol → atom count.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let quartz = Formula::parse("SiO2").unwrap();
/// assert_eq!(quartz.count("Si"), 1);
/// assert_eq!(quartz.count("O"), 2);
/// assert_eq!(quartz.total_atoms(), 3);
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Formula {
    /// Element symbol → total atom count.
    pub elements: BTreeMap<String, u32>,
}

impl Formula {
    /// Parse a chemical formula string.
    ///
    /// Supports:
    /// - Standard notation: `SiO2`, `CaCO3`, `KAlSi3O8`
    /// - Parenthesized or bracketed groups: `Mg3Si4O10(OH)2`, `Ca5(PO4)3F`,
    ///   `K[AlSi3O8]`
    /// - Unicode subscripts: `SiO₂`, `Mg₃Si₄O₁₀(OH)₂`
    /// - Hydrate / adduct notation with a leading coefficient after any of
    ///   `·` `•` `∙` `⋅` `*`: `CaSO4·2H2O`, `CuSO4*5H2O`. An ASCII `.` also
    ///   separates, except between two digits: `CaSO4.2H2O` could equally be
    ///   the decimal `4.2`, so such formulas return `None` — write
    ///   `CaSO4·2H2O` or `CaSO4*2H2O`.
    /// - Solid-solution notation: `(Mg,Fe)2SiO4` — includes all alternatives
    /// - Whitespace between tokens is ignored
    ///
    /// Returns `None` if the formula is empty, names an element that does not
    /// exist, contains any other character (charges, decimal or zero
    /// subscripts, unbalanced or empty brackets), nests groups more than 16
    /// deep, or has a count that overflows `u32`. Non-integer stoichiometry
    /// such as `Mg1.8Fe0.2SiO4` is not supported: write it as a solid
    /// solution, `(Mg,Fe)2SiO4`.
    ///
    /// # Examples
    ///
    /// ```
    /// # use khanij::*;
    /// let quartz = Formula::parse("SiO2").unwrap();
    /// assert_eq!(quartz.count("Si"), 1);
    /// assert_eq!(quartz.count("O"), 2);
    ///
    /// // Parenthesized groups work too
    /// let apatite = Formula::parse("Ca5(PO4)3F").unwrap();
    /// assert_eq!(apatite.count("P"), 3);
    /// assert_eq!(apatite.count("O"), 12);
    ///
    /// // Empty, unknown or malformed formulas return None
    /// assert!(Formula::parse("").is_none());
    /// assert!(Formula::parse("Xx2O").is_none());
    /// assert!(Formula::parse("Ca(OH2").is_none());
    /// ```
    #[must_use]
    pub fn parse(formula: &str) -> Option<Self> {
        let normalized = normalize_unicode(formula);
        // A '.' between digits is a decimal point (unsupported) or an
        // ambiguous hydrate; refuse rather than guess.
        let b = normalized.as_bytes();
        if (1..b.len().saturating_sub(1))
            .any(|i| b[i] == b'.' && b[i - 1].is_ascii_digit() && b[i + 1].is_ascii_digit())
        {
            return None;
        }
        let mut elements = BTreeMap::new();

        for part in normalized.split(is_hydrate_separator) {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            // Leading coefficient (e.g. "2H2O")
            let (coeff, rest) = split_leading_coefficient(part)?;
            let bytes = rest.as_bytes();
            let mut pos = 0;
            let group = parse_group(bytes, &mut pos, 0)?;
            // A closing bracket with no opener stops `parse_group` early.
            if pos != bytes.len() || group.is_empty() {
                return None;
            }
            merge_scaled(&mut elements, group, coeff)?;
        }

        if elements.is_empty() {
            None
        } else {
            Some(Self { elements })
        }
    }

    /// Total number of atoms in the formula (saturating at `u32::MAX`).
    ///
    /// # Examples
    ///
    /// ```
    /// # use khanij::*;
    /// let calcite = Formula::parse("CaCO3").unwrap();
    /// assert_eq!(calcite.total_atoms(), 5); // 1 Ca + 1 C + 3 O
    /// ```
    #[must_use]
    pub fn total_atoms(&self) -> u32 {
        self.elements
            .values()
            .fold(0u32, |acc, &n| acc.saturating_add(n))
    }

    /// Get atom count for a specific element.
    ///
    /// Returns `0` if the element is not present in the formula.
    ///
    /// # Examples
    ///
    /// ```
    /// # use khanij::*;
    /// let hematite = Formula::parse("Fe2O3").unwrap();
    /// assert_eq!(hematite.count("Fe"), 2);
    /// assert_eq!(hematite.count("O"), 3);
    /// assert_eq!(hematite.count("Si"), 0); // not present
    /// ```
    #[must_use]
    pub fn count(&self, symbol: &str) -> u32 {
        self.elements.get(symbol).copied().unwrap_or(0)
    }

    /// Convert to `(atomic_number, count)` pairs for kimiya `Molecule::new`.
    ///
    /// Requires the `chemistry` feature. Returns `None` if any element symbol
    /// is not recognised.
    #[cfg(feature = "chemistry")]
    #[must_use]
    pub fn to_atom_pairs(&self) -> Option<Vec<(u8, u32)>> {
        self.elements
            .iter()
            .map(|(sym, &count)| {
                kimiya::element::lookup_by_symbol(sym).map(|e| (e.atomic_number, count))
            })
            .collect()
    }

    /// Build a kimiya `Molecule` from this parsed formula.
    ///
    /// Requires the `chemistry` feature.
    #[cfg(feature = "chemistry")]
    #[must_use]
    pub fn to_molecule(&self) -> Option<kimiya::Molecule> {
        self.to_atom_pairs()
            .map(|pairs| kimiya::Molecule::new(&pairs))
    }

    /// Molecular weight in g/mol via kimiya.
    ///
    /// Requires the `chemistry` feature.
    #[cfg(feature = "chemistry")]
    #[must_use]
    pub fn molecular_weight(&self) -> Option<f64> {
        self.to_molecule().and_then(|m| m.molecular_weight().ok())
    }
}

/// Replace Unicode subscript digits with ASCII digits.
fn normalize_unicode(s: &str) -> Cow<'_, str> {
    if s.is_ascii() {
        return Cow::Borrowed(s); // no subscripts to replace, no allocation
    }
    s.chars()
        .map(|c| match c {
            '₀' => '0',
            '₁' => '1',
            '₂' => '2',
            '₃' => '3',
            '₄' => '4',
            '₅' => '5',
            '₆' => '6',
            '₇' => '7',
            '₈' => '8',
            '₉' => '9',
            _ => c,
        })
        .collect::<String>()
        .into()
}

/// Hydrate / adduct separators: middle dot, bullet, bullet operator, dot
/// operator, full stop and asterisk.
#[inline]
fn is_hydrate_separator(c: char) -> bool {
    matches!(c, '·' | '•' | '∙' | '⋅' | '.' | '*')
}

/// Split a leading integer coefficient from a formula fragment.
/// "2H2O" → (2, "H2O"), "H2O" → (1, "H2O"); a zero or overflowing
/// coefficient is `None`.
fn split_leading_coefficient(s: &str) -> Option<(u32, &str)> {
    let digits = s.bytes().take_while(u8::is_ascii_digit).count();
    if digits == 0 {
        return Some((1, s));
    }
    let n: u32 = s[..digits].parse().ok()?;
    if n == 0 {
        return None;
    }
    Some((n, &s[digits..]))
}

/// Add `count × factor` of every element in `group` to `into`, failing on
/// `u32` overflow.
fn merge_scaled(
    into: &mut BTreeMap<String, u32>,
    group: BTreeMap<String, u32>,
    factor: u32,
) -> Option<()> {
    for (sym, count) in group {
        let add = count.checked_mul(factor)?;
        let slot = into.entry(sym).or_insert(0);
        *slot = slot.checked_add(add)?;
    }
    Some(())
}

/// Parse a formula group up to the end of input or a closing bracket (left
/// for the caller), returning its element counts. Handles `(…)` and `[…]`
/// groups, commas for solid solutions `(Mg,Fe)`, whitespace and subscripts;
/// anything else is `None`.
fn parse_group(bytes: &[u8], pos: &mut usize, depth: usize) -> Option<BTreeMap<String, u32>> {
    let mut elements = BTreeMap::new();
    while *pos < bytes.len() {
        match bytes[*pos] {
            b')' | b']' => break,
            open @ (b'(' | b'[') => {
                if depth >= MAX_GROUP_DEPTH {
                    return None;
                }
                let close = if open == b'(' { b')' } else { b']' };
                *pos += 1;
                let group = parse_group(bytes, pos, depth + 1)?;
                if bytes.get(*pos) != Some(&close) || group.is_empty() {
                    return None;
                }
                *pos += 1;
                let multiplier = read_number(bytes, pos)?;
                merge_scaled(&mut elements, group, multiplier)?;
            }
            b',' => *pos += 1,
            b if b.is_ascii_whitespace() => *pos += 1,
            b'A'..=b'Z' => {
                let sym = read_element_symbol(bytes, pos)?;
                let count = read_number(bytes, pos)?;
                // Look up by &str first so a repeated symbol does not allocate
                if let Some(slot) = elements.get_mut(sym) {
                    *slot = u32::checked_add(*slot, count)?;
                } else {
                    elements.insert(sym.to_owned(), count);
                }
            }
            _ => return None,
        }
    }
    Some(elements)
}

/// Read an element symbol (an uppercase letter and an optional lowercase
/// one) and check it against the periodic table.
fn read_element_symbol<'a>(bytes: &'a [u8], pos: &mut usize) -> Option<&'a str> {
    let first = *bytes.get(*pos)?;
    if !first.is_ascii_uppercase() {
        return None;
    }
    let start = *pos;
    *pos += 1;
    let col = match bytes.get(*pos) {
        Some(&b) if b.is_ascii_lowercase() => {
            *pos += 1;
            usize::from(b - b'a') + 1
        }
        _ => 0,
    };
    if !VALID_SYMBOL[usize::from(first - b'A')][col] {
        return None;
    }
    std::str::from_utf8(&bytes[start..*pos]).ok()
}

/// Read an integer subscript: 1 if no digits follow, `None` if it is zero
/// or overflows `u32`.
fn read_number(bytes: &[u8], pos: &mut usize) -> Option<u32> {
    let start = *pos;
    while *pos < bytes.len() && bytes[*pos].is_ascii_digit() {
        *pos += 1;
    }
    if *pos == start {
        return Some(1);
    }
    let n: u32 = std::str::from_utf8(&bytes[start..*pos])
        .ok()?
        .parse()
        .ok()?;
    (n > 0).then_some(n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simple_oxide() {
        let f = Formula::parse("SiO2").unwrap();
        assert_eq!(f.count("Si"), 1);
        assert_eq!(f.count("O"), 2);
        assert_eq!(f.total_atoms(), 3);
    }

    #[test]
    fn carbonate() {
        let f = Formula::parse("CaCO3").unwrap();
        assert_eq!(f.count("Ca"), 1);
        assert_eq!(f.count("C"), 1);
        assert_eq!(f.count("O"), 3);
    }

    #[test]
    fn feldspar() {
        let f = Formula::parse("KAlSi3O8").unwrap();
        assert_eq!(f.count("K"), 1);
        assert_eq!(f.count("Al"), 1);
        assert_eq!(f.count("Si"), 3);
        assert_eq!(f.count("O"), 8);
    }

    #[test]
    fn parenthesized_group() {
        // Talc: Mg3Si4O10(OH)2
        let f = Formula::parse("Mg3Si4O10(OH)2").unwrap();
        assert_eq!(f.count("Mg"), 3);
        assert_eq!(f.count("Si"), 4);
        assert_eq!(f.count("O"), 12); // 10 + 2 from (OH)2
        assert_eq!(f.count("H"), 2);
    }

    #[test]
    fn unicode_subscripts() {
        let f = Formula::parse("SiO₂").unwrap();
        assert_eq!(f.count("Si"), 1);
        assert_eq!(f.count("O"), 2);
    }

    #[test]
    fn unicode_subscripts_complex() {
        let f = Formula::parse("Mg₃Si₄O₁₀(OH)₂").unwrap();
        assert_eq!(f.count("Mg"), 3);
        assert_eq!(f.count("Si"), 4);
        assert_eq!(f.count("O"), 12);
        assert_eq!(f.count("H"), 2);
    }

    #[test]
    fn hydrate() {
        // Gypsum: CaSO4·2H2O
        let f = Formula::parse("CaSO4·2H2O").unwrap();
        assert_eq!(f.count("Ca"), 1);
        assert_eq!(f.count("S"), 1);
        assert_eq!(f.count("O"), 6); // 4 + 2
        assert_eq!(f.count("H"), 4); // 2*2
    }

    #[test]
    fn solid_solution() {
        // Olivine: (Mg,Fe)2SiO4
        let f = Formula::parse("(Mg,Fe)2SiO4").unwrap();
        assert_eq!(f.count("Mg"), 2);
        assert_eq!(f.count("Fe"), 2);
        assert_eq!(f.count("Si"), 1);
        assert_eq!(f.count("O"), 4);
    }

    #[test]
    fn apatite() {
        // Ca5(PO4)3F
        let f = Formula::parse("Ca5(PO4)3F").unwrap();
        assert_eq!(f.count("Ca"), 5);
        assert_eq!(f.count("P"), 3);
        assert_eq!(f.count("O"), 12); // 4*3
        assert_eq!(f.count("F"), 1);
    }

    #[test]
    fn single_element() {
        let f = Formula::parse("C").unwrap();
        assert_eq!(f.count("C"), 1);
        assert_eq!(f.total_atoms(), 1);
    }

    #[test]
    fn nacl() {
        let f = Formula::parse("NaCl").unwrap();
        assert_eq!(f.count("Na"), 1);
        assert_eq!(f.count("Cl"), 1);
    }

    #[test]
    fn empty_returns_none() {
        assert!(Formula::parse("").is_none());
    }

    #[test]
    fn nested_parens() {
        // Muscovite: KAl2(AlSi3O10)(OH)2
        let f = Formula::parse("KAl2(AlSi3O10)(OH)2").unwrap();
        assert_eq!(f.count("K"), 1);
        assert_eq!(f.count("Al"), 3); // 2 + 1 from group
        assert_eq!(f.count("Si"), 3);
        assert_eq!(f.count("O"), 12); // 10 + 2
        assert_eq!(f.count("H"), 2);
    }

    #[test]
    fn fe2o3() {
        let f = Formula::parse("Fe2O3").unwrap();
        assert_eq!(f.count("Fe"), 2);
        assert_eq!(f.count("O"), 3);
    }

    #[test]
    fn missing_element_returns_zero() {
        let f = Formula::parse("SiO2").unwrap();
        assert_eq!(f.count("Fe"), 0);
    }

    #[test]
    fn ascii_dot_hydrate() {
        // A '.' not between digits separates a hydrate
        let f = Formula::parse("Na2CO3.H2O").unwrap();
        assert_eq!(f, Formula::parse("Na2CO3·H2O").unwrap());
        assert_eq!(f.count("H"), 2);
        assert_eq!(f.count("O"), 4);
        // Between digits it is ambiguous (hydrate or decimal): None, where
        // 1.1.0 skipped the '.' and the coefficient (H2 O5 for gypsum)
        assert!(Formula::parse("CaSO4.2H2O").is_none());
        assert!(Formula::parse("Fe2.5O3").is_none());
        assert!(Formula::parse("Mg1.8Fe1.2SiO4").is_none());
        assert!(Formula::parse("Ca1.5Mg1.5(CO3)3").is_none());
        assert_eq!(Formula::parse("CaSO4*2H2O").unwrap().count("H"), 4);
        assert_eq!(Formula::parse("CuSO4*5H2O").unwrap().count("H"), 10);
        assert_eq!(Formula::parse("CuSO4∙5H2O").unwrap().count("H"), 10);
        assert_eq!(Formula::parse("CuSO4⋅5H2O").unwrap().count("H"), 10);
    }

    #[test]
    fn brackets_and_whitespace() {
        let f = Formula::parse("K [AlSi3O8]").unwrap();
        assert_eq!(f, Formula::parse("KAlSi3O8").unwrap());
        let f = Formula::parse("KMg3[AlSi3O10](OH)2").unwrap();
        assert_eq!(f.count("O"), 12);
        assert_eq!(f.count("Mg"), 3);
    }

    #[test]
    fn rejects_malformed() {
        for bad in [
            "SiO2)Fe",        // stray closer (1.1.0 returned SiO2)
            "Ca(OH2",         // unclosed group
            "Ca(OH]2",        // mismatched brackets
            "Ca()2",          // empty group
            "SiO2!",          // unknown character
            "Fe2+",           // charge
            "Xx2O3",          // not an element
            "Hello",          // lowercase run
            "SiO0",           // zero subscript
            "0H2O",           // zero coefficient
            "CaSO4·2",        // coefficient with no formula
            "Mg1.8Fe0.2SiO4", // decimal stoichiometry
            "   ",
            "·",
        ] {
            assert!(Formula::parse(bad).is_none(), "{bad:?} should not parse");
        }
    }

    #[test]
    fn rejects_overflow() {
        // 1.1.0 silently replaced an overflowing coefficient with 1.
        assert!(Formula::parse("99999999999H2O").is_none());
        assert!(Formula::parse("H99999999999").is_none());
        assert!(Formula::parse("(H4000000000)2").is_none());
        assert!(Formula::parse("H4000000000H4000000000").is_none());
        // Large but representable counts are fine; totals saturate.
        let f = Formula::parse("H4000000000O4000000000").unwrap();
        assert_eq!(f.total_atoms(), u32::MAX);
    }

    #[test]
    fn deep_nesting_is_rejected_not_recursed() {
        // 1.1.0 recursed once per '(' and overflowed the stack on long input.
        let deep = format!("{}H{}", "(".repeat(100_000), ")".repeat(100_000));
        assert!(Formula::parse(&deep).is_none());
        let ok = format!("{}H{}", "(".repeat(16), ")".repeat(16));
        assert_eq!(Formula::parse(&ok).unwrap().count("H"), 1);
        let too_deep = format!("{}H{}", "(".repeat(17), ")".repeat(17));
        assert!(Formula::parse(&too_deep).is_none());
    }

    #[test]
    fn all_element_symbols_parse() {
        for sym in ELEMENT_SYMBOLS {
            let f = Formula::parse(sym).unwrap();
            assert_eq!(f.count(sym), 1, "{sym}");
        }
    }

    #[test]
    fn serde_roundtrip() {
        let f = Formula::parse("KAl2(AlSi3O10)(OH)2").unwrap();
        let json = serde_json::to_string(&f).unwrap();
        let back: Formula = serde_json::from_str(&json).unwrap();
        assert_eq!(f, back);
    }
}

#[cfg(all(test, feature = "chemistry"))]
mod chemistry_tests {
    use super::*;

    #[test]
    fn quartz_molecular_weight_via_parser() {
        let f = Formula::parse("SiO2").unwrap();
        let mw = f.molecular_weight().unwrap();
        assert!((mw - 60.08).abs() < 0.1, "SiO₂ should be ~60.08, got {mw}");
    }

    #[test]
    fn calcite_molecular_weight_via_parser() {
        let f = Formula::parse("CaCO3").unwrap();
        let mw = f.molecular_weight().unwrap();
        assert!(
            (mw - 100.09).abs() < 0.1,
            "CaCO₃ should be ~100.09, got {mw}"
        );
    }

    #[test]
    fn nacl_molecular_weight_via_parser() {
        let f = Formula::parse("NaCl").unwrap();
        let mw = f.molecular_weight().unwrap();
        assert!((mw - 58.44).abs() < 0.1, "NaCl should be ~58.44, got {mw}");
    }

    #[test]
    fn to_atom_pairs_valid() {
        let f = Formula::parse("Fe2O3").unwrap();
        let pairs = f.to_atom_pairs().unwrap();
        // Fe=26, O=8
        assert!(pairs.contains(&(26, 2)));
        assert!(pairs.contains(&(8, 3)));
    }

    #[test]
    fn gypsum_hydrate_weight() {
        // CaSO4·2H2O = 172.17 g/mol
        let f = Formula::parse("CaSO4·2H2O").unwrap();
        let mw = f.molecular_weight().unwrap();
        assert!(
            (mw - 172.17).abs() < 0.2,
            "Gypsum should be ~172.17, got {mw}"
        );
    }
}
