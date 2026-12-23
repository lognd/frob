//! The page model of one tutorial topic file: frontmatter, fenced examples, token count and digests.
//!
//! A topic file is the only place its text and examples live (docs/design/shared/tutorial.md
//! section 4). This module reads that file; [`crate::tutorial`] renders it and
//! [`crate::tutorial_check`] verifies it.
// frob:ticket 01MA2BQZZ3Z46N4PPYCMTXPMM9

use sha2::{Digest, Sha256};
use std::fmt::Write as _;

/// One embedded topic: the topic id (the file stem) and the full markdown.
pub type TopicFile = (&'static str, &'static str);

/// Embed the topic files of `product`, named by id, as a `&'static [TopicFile]` table.
///
/// The files are read from `embedded/docs/tutorial/<product>/` of the calling crate: copies of
/// `docs/tutorial/<product>/` that `cargo dev gen embedded` writes (and GEN001 checks).
#[macro_export]
macro_rules! tutorial_topics {
    ($product:literal, $($id:literal),* $(,)?) => {
        &[$((
            $id,
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/embedded/docs/tutorial/",
                $product,
                "/",
                $id,
                ".md"
            )),
        )),*] as &'static [$crate::TopicFile]
    };
}

/// The claimed (frontmatter) or computed status of a topic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Status {
    /// Every example runs today.
    Built,
    /// Describes a decision; no runnable example.
    Planned,
    /// Some words are built and some are planned.
    Partly,
}

impl Status {
    /// The frontmatter and JSON spelling.
    pub fn word(self) -> &'static str {
        match self {
            Self::Built => "built",
            Self::Planned => "planned",
            Self::Partly => "partly",
        }
    }

    fn parse(word: &str) -> Option<Self> {
        match word {
            "built" => Some(Self::Built),
            "planned" => Some(Self::Planned),
            "partly" => Some(Self::Partly),
            _ => None,
        }
    }
}

/// The parsed frontmatter of a topic file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Front {
    /// The topic id; must equal the file stem.
    pub id: String,
    /// The page title.
    pub title: String,
    /// The status the page claims; the checker computes the true one.
    pub status: Status,
    /// The slice that builds the planned part, required unless `built`.
    pub slice: Option<String>,
    /// For `partly`, the planned words the page uses, as the checker will compute them.
    pub planned: Vec<String>,
    /// `next:` lines: id and title. The menu is appended by the renderer.
    pub next: Vec<(String, String)>,
    /// Menu only: the topic ids in order.
    pub topics: Vec<String>,
    /// Digest of the definitions of the commands, flags and rules the page uses, as last read
    /// (lock d); the checker computes the current one and fails the page when they differ.
    pub defs: Option<String>,
}

/// One fenced block of a topic body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fence {
    /// The language word of the info string.
    pub lang: String,
    /// The `key=value` attributes and bare flags after the language.
    pub attrs: Vec<(String, String)>,
    /// The block text, newline-terminated lines.
    pub source: String,
    /// 1-based line of the opening fence in the file.
    pub line: usize,
    /// The nearest heading above it, lower-cased (for `planned` sections).
    pub section: String,
}

impl Fence {
    /// The value of attribute `key` (`expect=clean`), or empty for a bare flag.
    pub fn attr(&self, key: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }

    /// True when the block is a runnable example (anything but `text`).
    pub fn runnable(&self) -> bool {
        self.lang != "text"
    }

    /// True when the block sits under a heading that starts with `planned`.
    pub fn in_planned_section(&self) -> bool {
        self.section.starts_with("planned")
    }
}

/// A topic file split into frontmatter and body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    /// The frontmatter.
    pub front: Front,
    /// Everything after the closing `---`, without the leading blank line.
    pub body: String,
    /// 1-based line of the first body line in the file.
    pub body_line: usize,
}

/// The text with `\r\n` folded to `\n`, so digests do not depend on checkout line endings.
pub fn normalize(text: &str) -> String {
    text.replace("\r\n", "\n")
}

fn front_error(line: usize, message: &str) -> String {
    format!("line {line}: {message}")
}

/// Apply one `key: value` frontmatter line to `front`.
fn set_key(front: &mut Front, key: &str, value: &str, line: usize) -> Result<(), String> {
    match key {
        "id" => value.clone_into(&mut front.id),
        "title" => value.clone_into(&mut front.title),
        "status" => {
            front.status = Status::parse(value)
                .ok_or_else(|| front_error(line, "status is built, planned or partly"))?;
        }
        "slice" => front.slice = Some(value.to_owned()),
        "defs" => front.defs = Some(value.to_owned()),
        "planned" => {
            front.planned = value
                .split(',')
                .map(|w| w.trim().to_owned())
                .filter(|w| !w.is_empty())
                .collect();
        }
        "next" => {
            let (id, title) = value
                .split_once('|')
                .ok_or_else(|| front_error(line, "next is `id | title`"))?;
            front
                .next
                .push((id.trim().to_owned(), title.trim().to_owned()));
        }
        "topic" => front.topics.push(value.to_owned()),
        "tokens" | "uses" => {
            return Err(front_error(
                line,
                &format!("`{key}` is computed (see docs/tutorial/MANIFEST.toml), never written"),
            ));
        }
        other => {
            return Err(front_error(
                line,
                &format!("unknown frontmatter key `{other}`"),
            ));
        }
    }
    Ok(())
}

/// Split `text` into frontmatter and body.
///
/// # Errors
/// A message naming the line when the frontmatter is missing, malformed or has an unknown key.
pub fn parse_page(text: &str) -> Result<Page, String> {
    let text = normalize(text);
    let mut lines = text.split('\n');
    if lines.next() != Some("---") {
        return Err(front_error(1, "a topic file starts with `---` frontmatter"));
    }
    let mut front = Front {
        id: String::new(),
        title: String::new(),
        status: Status::Built,
        slice: None,
        planned: Vec::new(),
        next: Vec::new(),
        topics: Vec::new(),
        defs: None,
    };
    let mut line_no = 1;
    let mut closed = false;
    for line in lines.by_ref() {
        line_no += 1;
        if line == "---" {
            closed = true;
            break;
        }
        let (key, value) = line
            .split_once(':')
            .ok_or_else(|| front_error(line_no, "expected `key: value`"))?;
        set_key(&mut front, key.trim(), value.trim(), line_no)?;
    }
    if !closed {
        return Err(front_error(line_no, "frontmatter is not closed by `---`"));
    }
    if front.id.is_empty() || front.title.is_empty() {
        return Err(front_error(1, "id and title are required"));
    }
    let rest: Vec<&str> = lines.collect();
    let blank = rest.iter().take_while(|l| l.is_empty()).count();
    Ok(Page {
        front,
        body: rest[blank..].join("\n"),
        body_line: line_no + 1 + blank,
    })
}

/// The info string split into language and attributes.
fn parse_info(info: &str) -> (String, Vec<(String, String)>) {
    let mut words = info.split_whitespace();
    let lang = words.next().unwrap_or_default().to_owned();
    let attrs = words
        .map(|w| match w.split_once('=') {
            Some((k, v)) => (k.to_owned(), v.to_owned()),
            None => (w.to_owned(), String::new()),
        })
        .collect();
    (lang, attrs)
}

/// Every fenced block of the body; `body_line` is the file line of body line 1.
pub fn fences(page: &Page) -> Vec<Fence> {
    let mut out = Vec::new();
    let mut open: Option<Fence> = None;
    let mut section = String::new();
    for (i, line) in page.body.lines().enumerate() {
        let line_no = page.body_line + i;
        if let Some(fence) = open.as_mut() {
            if line.trim_end() == "```" {
                out.extend(open.take());
            } else {
                fence.source.push_str(line);
                fence.source.push('\n');
            }
        } else if let Some(info) = line.strip_prefix("```") {
            let (lang, attrs) = parse_info(info);
            open = Some(Fence {
                lang,
                attrs,
                source: String::new(),
                line: line_no,
                section: section.clone(),
            });
        } else if line.starts_with('#') {
            section = line.trim_start_matches('#').trim().to_ascii_lowercase();
        }
    }
    out.extend(open);
    out
}

/// The token count of a page: bytes of the text divided by four, rounded up (docs/design/shared/tutorial.md section 2).
pub fn tokens(page: &Page) -> usize {
    page.body.len().div_ceil(4)
}

/// Lowercase hex sha256 of `text` after line-ending normalization.
// frob:ticket 01MA2TQ46M03BZSRYP9HGEKVVD
pub fn sha256_hex(text: &str) -> String {
    let digest = Sha256::digest(normalize(text).as_bytes());
    digest.iter().fold(String::new(), |mut out, b| {
        write!(out, "{b:02x}").ok();
        out
    })
}

/// The digest of one product's topic set: sha256 over `id:sha256(file)` lines sorted by id.
pub fn product_digest(files: &[TopicFile]) -> String {
    let mut lines: Vec<String> = files
        .iter()
        .map(|(id, text)| format!("{id}:{}\n", sha256_hex(text)))
        .collect();
    lines.sort();
    sha256_hex(&lines.concat())
}

// frob:ticket 01MA2H8GBAKVQSYSFSZ8A4MSHB
// frob:ticket 01MA2TQ46M03BZSRYP9HGEKVVD
/// The generated text of `docs/tutorial/MANIFEST.toml` under the first-line `marker` for `sets`, each a product name and its topic files.
///
/// Only derived fields: per topic its token count and computed status. The digests of the prose
/// are not here; they are `frob.lock` rows that only `frob ack` writes (docs/design/shared/drift-lock-v2.md
/// section 3.2, tutorial.md lock c).
pub fn manifest_toml(marker: &str, sets: &[(String, Vec<(String, String)>)]) -> String {
    let mut sorted: Vec<&(String, Vec<(String, String)>)> = sets.iter().collect();
    sorted.sort_by(|a, b| a.0.cmp(&b.0));
    let mut topics = String::new();
    for (product, files) in sorted {
        let mut sorted_files: Vec<&(String, String)> = files.iter().collect();
        sorted_files.sort_by(|a, b| a.0.cmp(&b.0));
        for (id, text) in sorted_files {
            let (status, count) =
                parse_page(text).map_or(("invalid", 0), |p| (p.front.status.word(), tokens(&p)));
            write!(
                topics,
                "\n[[topic]]\nproduct = \"{product}\"\nid = \"{id}\"\ntokens = {count}\nstatus = \"{status}\"\n"
            )
            .ok();
        }
    }
    format!(
        "# {marker}\n# Derived fields only. A topic's digest is a frob.lock row: edit a topic, then read it and run `frob ack docs/tutorial/<product>/<id>.md --reason ...` (lock c, docs/design/shared/drift-lock-v2.md section 3.2).\n{topics}"
    )
}
