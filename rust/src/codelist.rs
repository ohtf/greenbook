// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Reading `.codelist` files, the plain-text code list format of `sct`
//! (<https://github.com/pacharanero/sct>, `docs/commands/codelist.md`).
//!
//! A codelist is YAML front matter between `---` lines, then one concept per
//! line: the code, whitespace, then its term. Lines starting with `#` are
//! comments, explicit exclusions (`# <code> <term>`) or pending review items
//! (`# ? <code> <term>`); none of them are members. greenbook only needs the
//! members, so the front matter is skipped rather than parsed.

/// One member of a codelist.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Member {
    pub code: String,
    pub term: String,
}

/// Why a codelist could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CodelistProblem {
    /// The file opens with `---` but the front matter never closes.
    UnclosedFrontMatter,
    /// A member line whose first token is not a code: letters, digits, `.`,
    /// `_` or `-`, starting with a letter or digit.
    BadLine { line: usize, text: String },
    /// The same code listed twice.
    Duplicate { code: String },
}

impl std::fmt::Display for CodelistProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnclosedFrontMatter => write!(f, "the front matter has no closing `---`"),
            Self::BadLine { line, text } => {
                write!(f, "line {line} is not `<code> <term>`: {text:?}")
            }
            Self::Duplicate { code } => write!(f, "code {code} is listed twice"),
        }
    }
}

/// The members of a codelist, in file order.
pub fn parse_members(text: &str) -> Result<Vec<Member>, CodelistProblem> {
    let mut lines = text.lines().enumerate().peekable();
    if lines.peek().is_some_and(|(_, l)| l.trim() == "---") {
        lines.next();
        loop {
            match lines.next() {
                Some((_, l)) if l.trim() == "---" => break,
                Some(_) => continue,
                None => return Err(CodelistProblem::UnclosedFrontMatter),
            }
        }
    }
    let mut members: Vec<Member> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for (i, line) in lines {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (code, term) = match line.split_once(char::is_whitespace) {
            Some((code, term)) => (code, term.trim()),
            None => (line, ""),
        };
        let valid = code.starts_with(|c: char| c.is_ascii_alphanumeric())
            && code
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'));
        if !valid {
            return Err(CodelistProblem::BadLine {
                line: i + 1,
                text: line.to_string(),
            });
        }
        if !seen.insert(code.to_string()) {
            return Err(CodelistProblem::Duplicate {
                code: code.to_string(),
            });
        }
        members.push(Member {
            code: code.to_string(),
            term: term.to_string(),
        });
    }
    Ok(members)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_members_and_skips_front_matter_comments_and_exclusions() {
        let text = "---\nid: x\ntitle: X\n---\n\n# concepts\n\n111 First thing\n# 222 Excluded thing\n# ? 333 Pending thing\n444   Second   thing \n";
        let members = parse_members(text).unwrap();
        assert_eq!(
            members,
            vec![
                Member {
                    code: "111".into(),
                    term: "First thing".into()
                },
                Member {
                    code: "444".into(),
                    term: "Second   thing".into()
                },
            ]
        );
    }

    #[test]
    fn a_file_without_front_matter_is_just_members() {
        assert_eq!(parse_members("1 One\n").unwrap().len(), 1);
    }

    #[test]
    fn rejects_unclosed_front_matter_bad_lines_and_duplicates() {
        assert_eq!(
            parse_members("---\nid: x\n"),
            Err(CodelistProblem::UnclosedFrontMatter)
        );
        assert!(matches!(
            parse_members("12;3 Not a code\n"),
            Err(CodelistProblem::BadLine { line: 1, .. })
        ));
        assert_eq!(
            parse_members("synthetic-mmr A made-up code\n").unwrap()[0].code,
            "synthetic-mmr"
        );
        assert_eq!(
            parse_members("1 One\n1 Again\n"),
            Err(CodelistProblem::Duplicate { code: "1".into() })
        );
    }
}
