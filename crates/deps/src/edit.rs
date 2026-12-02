//! Format-preserving edits to manifests: package.json (and other JSON
//! objects) and the YAML catalogs of pnpm-workspace.yaml and .yarnrc.yml.
//!
//! Only the value, key or line that changes is touched: indentation, key
//! order, quotes and the trailing newline stay as they are. Pure functions
//! over text, so the CLI and Grepkon can share them.

/// A byte order mark, which some editors write at the start of a file.
pub const BOM: &str = "\u{feff}";

/// `text` without a leading byte order mark.
pub fn without_bom(text: &str) -> &str {
    text.strip_prefix(BOM).unwrap_or(text)
}

/// A member of a JSON object, by byte offsets into the text.
#[derive(Debug, Clone)]
struct Member {
    key: String,
    /// The key, quotes included.
    key_start: usize,
    value_start: usize,
    value_end: usize,
}

/// A JSON object: its braces and members.
#[derive(Debug, Clone)]
struct Object {
    open: usize,
    close: usize,
    members: Vec<Member>,
}

struct Scanner<'a> {
    text: &'a [u8],
}

impl Scanner<'_> {
    fn skip_space(&self, mut at: usize) -> usize {
        while at < self.text.len() && matches!(self.text[at], b' ' | b'\t' | b'\n' | b'\r') {
            at += 1;
        }
        at
    }

    /// The end of the string starting at `at` (a quote), after its closing quote.
    fn string_end(&self, at: usize) -> Result<usize, String> {
        let mut i = at + 1;
        while i < self.text.len() {
            match self.text[i] {
                b'\\' => i += 2,
                b'"' => return Ok(i + 1),
                _ => i += 1,
            }
        }
        Err("unterminated string".into())
    }

    /// The end of the value starting at `at`.
    fn value_end(&self, at: usize) -> Result<usize, String> {
        match self.text.get(at) {
            Some(b'"') => self.string_end(at),
            Some(b'{') | Some(b'[') => {
                let mut depth = 0usize;
                let mut i = at;
                while i < self.text.len() {
                    match self.text[i] {
                        b'"' => {
                            i = self.string_end(i)?;
                            continue;
                        }
                        b'{' | b'[' => depth += 1,
                        b'}' | b']' => {
                            depth -= 1;
                            if depth == 0 {
                                return Ok(i + 1);
                            }
                        }
                        _ => {}
                    }
                    i += 1;
                }
                Err("unterminated object or array".into())
            }
            Some(_) => {
                let mut i = at;
                while i < self.text.len()
                    && !matches!(
                        self.text[i],
                        b',' | b'}' | b']' | b' ' | b'\t' | b'\n' | b'\r'
                    )
                {
                    i += 1;
                }
                if i == at {
                    return Err(format!("expected a value at byte {at}"));
                }
                Ok(i)
            }
            None => Err("unexpected end of JSON".into()),
        }
    }

    fn object(&self, open: usize) -> Result<Object, String> {
        if self.text.get(open) != Some(&b'{') {
            return Err(format!("expected an object at byte {open}"));
        }
        let mut members = Vec::new();
        let mut i = self.skip_space(open + 1);
        loop {
            match self.text.get(i) {
                Some(b'}') => {
                    return Ok(Object {
                        open,
                        close: i,
                        members,
                    })
                }
                Some(b'"') => {
                    let key_end = self.string_end(i)?;
                    let key: String = serde_json::from_slice(&self.text[i..key_end])
                        .map_err(|e| format!("bad key: {e}"))?;
                    let colon = self.skip_space(key_end);
                    if self.text.get(colon) != Some(&b':') {
                        return Err(format!("expected ':' after \"{key}\""));
                    }
                    let value_start = self.skip_space(colon + 1);
                    let value_end = self.value_end(value_start)?;
                    members.push(Member {
                        key,
                        key_start: i,
                        value_start,
                        value_end,
                    });
                    i = self.skip_space(value_end);
                    if self.text.get(i) == Some(&b',') {
                        i = self.skip_space(i + 1);
                    }
                }
                Some(other) => {
                    return Err(format!("unexpected '{}' at byte {i}", char::from(*other)))
                }
                None => return Err("unterminated object".into()),
            }
        }
    }
}

/// The object at `path` (keys from the root object), if every key is there
/// and holds an object.
fn find_object(text: &str, path: &[&str]) -> Result<Option<Object>, String> {
    let scanner = Scanner {
        text: text.as_bytes(),
    };
    // A byte order mark before the document is kept, not parsed.
    let start = if text.starts_with(BOM) { BOM.len() } else { 0 };
    let mut object = scanner.object(scanner.skip_space(start))?;
    for key in path {
        let Some(member) = object.members.iter().find(|m| m.key == *key) else {
            return Ok(None);
        };
        if text.as_bytes().get(member.value_start) != Some(&b'{') {
            return Ok(None);
        }
        object = scanner.object(member.value_start)?;
    }
    Ok(Some(object))
}

fn newline(text: &str) -> &'static str {
    if text.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    }
}

/// The whitespace before `at` on its line.
fn indent_before(text: &str, at: usize) -> Option<&str> {
    let line_start = text[..at].rfind('\n').map_or(0, |i| i + 1);
    let indent = &text[line_start..at];
    indent
        .chars()
        .all(|c| c == ' ' || c == '\t')
        .then_some(indent)
}

/// One level of indentation, as the file uses it.
fn indent_unit(text: &str) -> String {
    for line in text.lines().skip(1) {
        let indent: String = line
            .chars()
            .take_while(|c| *c == ' ' || *c == '\t')
            .collect();
        if !indent.is_empty() {
            return indent;
        }
    }
    "  ".into()
}

fn quote(text: &str) -> String {
    serde_json::to_string(text).unwrap_or_else(|_| format!("\"{text}\""))
}

fn is_sorted(members: &[Member]) -> bool {
    members.windows(2).all(|pair| pair[0].key <= pair[1].key)
}

/// Where a new key goes: sorted position when the keys are sorted, else last.
fn insert_position(members: &[Member], key: &str) -> usize {
    if members.len() > 1 && is_sorted(members) || members.len() == 1 {
        members
            .iter()
            .position(|m| m.key.as_str() > key)
            .unwrap_or(members.len())
    } else {
        members.len()
    }
}

/// Insert `"key": value_json` into `object` at `position`.
fn insert_member(
    text: &str,
    object: &Object,
    position: usize,
    key: &str,
    value_json: &str,
) -> String {
    let nl = newline(text);
    let entry = format!("{}: {value_json}", quote(key));
    let members = &object.members;
    if members.is_empty() {
        let outer = indent_before(text, object.open)
            .map(str::to_string)
            .unwrap_or_else(|| {
                // The object opens after a key: its line's indent.
                let line_start = text[..object.open].rfind('\n').map_or(0, |i| i + 1);
                text[line_start..]
                    .chars()
                    .take_while(|c| *c == ' ' || *c == '\t')
                    .collect()
            });
        let inner = format!("{outer}{}", indent_unit(text));
        return format!(
            "{}{{{nl}{inner}{entry}{nl}{outer}}}{}",
            &text[..object.open],
            &text[object.close + 1..]
        );
    }
    let single_line = !text[object.open..object.close].contains('\n');
    if single_line {
        return if position == members.len() {
            let end = members[position - 1].value_end;
            format!("{}, {entry}{}", &text[..end], &text[end..])
        } else {
            let start = members[position].key_start;
            format!("{}{entry}, {}", &text[..start], &text[start..])
        };
    }
    let indent = indent_before(text, members[0].key_start)
        .unwrap_or("  ")
        .to_string();
    if position == members.len() {
        let end = members[position - 1].value_end;
        format!("{},{nl}{indent}{entry}{}", &text[..end], &text[end..])
    } else {
        let start = members[position].key_start;
        format!("{}{entry},{nl}{indent}{}", &text[..start], &text[start..])
    }
}

/// Remove member `index` of `object`, with its comma.
fn remove_member(text: &str, object: &Object, index: usize) -> String {
    let members = &object.members;
    let member = &members[index];
    if members.len() == 1 {
        return format!("{}{}", &text[..object.open + 1], &text[object.close..]);
    }
    if index + 1 < members.len() {
        let next = members[index + 1].key_start;
        // From this key to the next one: the next keeps this one's indent.
        format!("{}{}", &text[..member.key_start], &text[next..])
    } else {
        let previous = members[index - 1].value_end;
        format!("{}{}", &text[..previous], &text[member.value_end..])
    }
}

/// Set `key` in the object at `path` to the string `value`. When the object
/// is missing, it is created (one level) after `after`'s last present key,
/// or at the end. Returns the new text and the old value, if any.
pub fn json_set(
    text: &str,
    path: &[&str],
    key: &str,
    value: &str,
    after: &[&str],
) -> Result<(String, Option<String>), String> {
    match find_object(text, path)? {
        Some(object) => {
            if let Some(member) = object.members.iter().find(|m| m.key == key) {
                let old: Option<String> =
                    serde_json::from_str(&text[member.value_start..member.value_end]).ok();
                let edited = format!(
                    "{}{}{}",
                    &text[..member.value_start],
                    quote(value),
                    &text[member.value_end..]
                );
                return Ok((edited, old));
            }
            let position = insert_position(&object.members, key);
            Ok((
                insert_member(text, &object, position, key, &quote(value)),
                None,
            ))
        }
        None => {
            let (name, parent_path) = path.split_last().ok_or("the document is not an object")?;
            let parent = find_object(text, parent_path)?
                .ok_or_else(|| format!("no object at {}", parent_path.join(".")))?;
            let position = after
                .iter()
                .filter_map(|section| parent.members.iter().position(|m| m.key == *section))
                .max()
                .map_or(parent.members.len(), |index| index + 1);
            // The new object is written one line per member, as the file indents.
            let unit = indent_unit(text);
            let indent = parent
                .members
                .first()
                .and_then(|m| indent_before(text, m.key_start))
                .unwrap_or(&unit)
                .to_string();
            let nl = newline(text);
            let object_json = format!(
                "{{{nl}{indent}{unit}{}: {}{nl}{indent}}}",
                quote(key),
                quote(value)
            );
            Ok((
                insert_member(text, &parent, position, name, &object_json),
                None,
            ))
        }
    }
}

/// Remove `key` from the object at `path`. Returns the new text and the old
/// value; the text is unchanged when the key is not there.
pub fn json_remove(
    text: &str,
    path: &[&str],
    key: &str,
) -> Result<(String, Option<String>), String> {
    let Some(object) = find_object(text, path)? else {
        return Ok((text.to_string(), None));
    };
    let Some(index) = object.members.iter().position(|m| m.key == key) else {
        return Ok((text.to_string(), None));
    };
    let member = &object.members[index];
    let old: Option<String> =
        serde_json::from_str(&text[member.value_start..member.value_end]).ok();
    Ok((remove_member(text, &object, index), old))
}

/// Rename `from` to `to` in the object at `path`, setting its value to
/// `value` when given. A sorted object stays sorted; otherwise the key keeps
/// its place. When `to` is already a key there, `from` is removed and `to`
/// keeps its place and value, or gets `value` when given: a key is never
/// written twice. Returns the new text and the old value.
pub fn json_rename(
    text: &str,
    path: &[&str],
    from: &str,
    to: &str,
    value: Option<&str>,
) -> Result<(String, Option<String>), String> {
    let Some(object) = find_object(text, path)? else {
        return Ok((text.to_string(), None));
    };
    let Some(index) = object.members.iter().position(|m| m.key == from) else {
        return Ok((text.to_string(), None));
    };
    let member = &object.members[index];
    let old: Option<String> =
        serde_json::from_str(&text[member.value_start..member.value_end]).ok();
    if from != to && object.members.iter().any(|m| m.key == to) {
        let removed = remove_member(text, &object, index);
        let edited = match value {
            Some(value) => json_set(&removed, path, to, value, &[])?.0,
            None => removed,
        };
        return Ok((edited, old));
    }
    let new_value = match value {
        Some(value) => quote(value),
        None => text[member.value_start..member.value_end].to_string(),
    };
    let sorted = object.members.len() > 1 && is_sorted(&object.members);
    let others: Vec<Member> = object
        .members
        .iter()
        .filter(|m| m.key != from)
        .cloned()
        .collect();
    let stays_sorted = {
        let at = insert_position(&others, to);
        at == index
    };
    if !sorted || stays_sorted {
        let key_end = Scanner {
            text: text.as_bytes(),
        }
        .string_end(member.key_start)?;
        let edited = format!(
            "{}{}{}{}{}",
            &text[..member.key_start],
            quote(to),
            &text[key_end..member.value_start],
            new_value,
            &text[member.value_end..]
        );
        return Ok((edited, old));
    }
    // Sorted, and the new name sorts elsewhere: remove, then insert sorted.
    let removed = remove_member(text, &object, index);
    let object = find_object(&removed, path)?.ok_or("the object went missing")?;
    let position = insert_position(&object.members, to);
    Ok((
        insert_member(&removed, &object, position, to, &new_value),
        old,
    ))
}

/// The string members of the object at `path`, in order.
pub fn json_entries(text: &str, path: &[&str]) -> Result<Vec<(String, String)>, String> {
    let Some(object) = find_object(text, path)? else {
        return Ok(Vec::new());
    };
    Ok(object
        .members
        .iter()
        .filter_map(|m| {
            let value: String = serde_json::from_str(&text[m.value_start..m.value_end]).ok()?;
            Some((m.key.clone(), value))
        })
        .collect())
}

/// The members of the object at `path`, in order, with their values.
pub fn json_members(text: &str, path: &[&str]) -> Result<Vec<(String, serde_json::Value)>, String> {
    let Some(object) = find_object(text, path)? else {
        return Ok(Vec::new());
    };
    Ok(object
        .members
        .iter()
        .filter_map(|m| {
            let value = serde_json::from_str(&text[m.value_start..m.value_end]).ok()?;
            Some((m.key.clone(), value))
        })
        .collect())
}

// ------------------------------------------------------------------ YAML ---

/// A YAML mapping found by lines: the key line, and its entries' lines.
#[derive(Clone, Copy)]
struct Block {
    /// Index of the line after the key line; entries start here.
    start: usize,
    /// Index after the last entry line.
    end: usize,
    /// Indent of the entries, when there are any.
    entry_indent: Option<usize>,
    /// Indent of the key line.
    indent: usize,
}

fn line_indent(line: &str) -> usize {
    line.chars().take_while(|c| *c == ' ').count()
}

fn is_blank_or_comment(line: &str) -> bool {
    let trimmed = line.trim();
    trimmed.is_empty() || trimmed.starts_with('#')
}

/// `key:` alone on a line (a block mapping follows), with its key unquoted.
fn block_key(line: &str) -> Option<String> {
    let trimmed = line.trim_end();
    let content = trimmed.trim_start();
    let without_comment = match content.find(" #") {
        Some(at) => content[..at].trim_end(),
        None => content,
    };
    let key = without_comment.strip_suffix(':')?;
    Some(unquote(key.trim()))
}

fn unquote(text: &str) -> String {
    let t = text.trim();
    if t.len() >= 2
        && ((t.starts_with('\'') && t.ends_with('\'')) || (t.starts_with('"') && t.ends_with('"')))
    {
        t[1..t.len() - 1].to_string()
    } else {
        t.to_string()
    }
}

/// The block of `key` among the children of `parent` (or at the top level).
fn find_block(lines: &[&str], parent: Option<&Block>, key: &str) -> Option<Block> {
    let (from, to, indent) = match parent {
        Some(parent) => (parent.start, parent.end, parent.entry_indent?),
        None => (0, lines.len(), 0),
    };
    for i in from..to {
        let line = lines[i];
        if is_blank_or_comment(line) || line_indent(line) != indent {
            continue;
        }
        if block_key(line).as_deref() != Some(key) {
            continue;
        }
        let mut end = i + 1;
        let mut entry_indent = None;
        let mut last = i + 1;
        while end < lines.len() {
            let next = lines[end];
            if is_blank_or_comment(next) {
                end += 1;
                continue;
            }
            let next_indent = line_indent(next);
            if next_indent <= indent {
                break;
            }
            entry_indent.get_or_insert(next_indent);
            end += 1;
            last = end;
        }
        return Some(Block {
            start: i + 1,
            end: last,
            entry_indent,
            indent,
        });
    }
    None
}

/// `key: value` on one line: (indent, key, value text as written, comment).
fn entry(line: &str) -> Option<(usize, String, String)> {
    let indent = line_indent(line);
    let content = &line[indent..];
    let (key, rest) = if let Some(quoted) = content.strip_prefix('\'') {
        let end = quoted.find('\'')?;
        (quoted[..end].to_string(), &quoted[end + 1..])
    } else if let Some(quoted) = content.strip_prefix('"') {
        let end = quoted.find('"')?;
        (quoted[..end].to_string(), &quoted[end + 1..])
    } else {
        let colon = content.find(':')?;
        (content[..colon].trim().to_string(), &content[colon..])
    };
    let value = rest.trim_start().strip_prefix(':')?.trim();
    Some((indent, key, value.to_string()))
}

/// A YAML scalar's text as written: quotes removed, comment dropped.
fn scalar(text: &str) -> String {
    let t = text.trim();
    if t.starts_with('\'') || t.starts_with('"') {
        let q = &t[..1];
        if let Some(end) = t[1..].find(q) {
            return t[1..1 + end].to_string();
        }
    }
    match t.find(" #") {
        Some(at) => t[..at].trim().to_string(),
        None => t.to_string(),
    }
}

/// `value` as a YAML scalar, quoted the way `like` (the old value) was, or
/// with single quotes when YAML would read it as something else.
fn yaml_scalar(value: &str, like: Option<&str>) -> String {
    let quote_char = like.and_then(|old| {
        let t = old.trim();
        t.chars().next().filter(|c| *c == '\'' || *c == '"')
    });
    let needs_quotes = value.is_empty()
        || value == "~"
        || value.chars().next().is_some_and(|c| {
            "*&!|>'\"%@`{[#,?-:".contains(c)
                && !(c == '-' && value.len() > 1 && value.as_bytes()[1].is_ascii_digit())
        })
        || value.contains(": ")
        || value.contains(" #");
    match quote_char {
        Some('"') => quote(value),
        Some(_) => format!("'{}'", value.replace('\'', "''")),
        None if needs_quotes => format!("'{}'", value.replace('\'', "''")),
        None => value.to_string(),
    }
}

fn yaml_key(key: &str) -> String {
    if key.starts_with('@') || key.contains(':') || key.contains(' ') || key.contains('#') {
        format!("'{key}'")
    } else {
        key.to_string()
    }
}

/// The block at `path`, keys from the top level.
fn path_block(lines: &[&str], path: &[&str]) -> Option<Block> {
    let mut block: Option<Block> = None;
    for key in path {
        block = Some(find_block(lines, block.as_ref(), key)?);
    }
    block
}

/// The path of a YAML catalog: `catalog` for the default one, or
/// `catalogs` then its name.
fn catalog_block(lines: &[&str], catalog: &str) -> Option<Block> {
    if catalog == "default" {
        if let Some(block) = find_block(lines, None, "catalog") {
            return Some(block);
        }
    }
    path_block(lines, &["catalogs", catalog])
}

/// A value's anchor (`&name value`) and the value after it.
fn split_anchor(value: &str) -> (Option<&str>, &str) {
    let value = value.trim();
    match value.strip_prefix('&') {
        Some(rest) => {
            let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
            (Some(&rest[..end]), rest[end..].trim_start())
        }
        None => (None, value),
    }
}

/// The anchor an alias value (`*name`) refers to.
fn alias(value: &str) -> Option<&str> {
    let rest = value.trim().strip_prefix('*')?;
    let name = rest.split(char::is_whitespace).next()?;
    (!name.is_empty()).then_some(name)
}

/// A scalar as written, and the comment after it (with its leading space).
fn split_comment(body: &str) -> (&str, &str) {
    match body.chars().next() {
        Some(q @ ('\'' | '"')) => match body[1..].find(q) {
            Some(end) => body.split_at(end + 2),
            None => (body, ""),
        },
        _ => match body.find(" #") {
            Some(at) => body.split_at(at),
            None => (body, ""),
        },
    }
}

/// The scalar anchors a YAML text defines, `key: &name value` or
/// `- &name value`, by name.
fn yaml_anchors(lines: &[&str]) -> std::collections::HashMap<String, String> {
    let mut anchors = std::collections::HashMap::new();
    for line in lines {
        if is_blank_or_comment(line) {
            continue;
        }
        let value = match entry(line) {
            Some((_, _, value)) => value,
            None => match line.trim().strip_prefix("- ") {
                Some(item) => item.trim().to_string(),
                None => continue,
            },
        };
        if let (Some(anchor), body) = split_anchor(&value) {
            if !body.is_empty() {
                anchors.insert(anchor.to_string(), scalar(body));
            }
        }
    }
    anchors
}

/// What an entry's value means: an alias gives its anchor's value, an
/// anchored value the value itself; None for an alias to no anchor.
fn resolve_value(
    value: &str,
    anchors: &std::collections::HashMap<String, String>,
) -> Option<String> {
    if let Some(name) = alias(value) {
        return anchors.get(name).cloned();
    }
    let (_, body) = split_anchor(value);
    Some(scalar(body))
}

/// The entries of a block mapping, aliases resolved.
fn block_entries(
    lines: &[&str],
    block: &Block,
    anchors: &std::collections::HashMap<String, String>,
) -> Vec<(String, String)> {
    (block.start..block.end)
        .filter_map(|i| {
            let line = lines[i];
            if is_blank_or_comment(line) || Some(line_indent(line)) != block.entry_indent {
                return None;
            }
            let (_, key, value) = entry(line)?;
            Some((key, resolve_value(&value, anchors)?))
        })
        .collect()
}

/// A YAML value as a range, for the mappings only a YAML parser reads.
fn yaml_value_text(value: &serde_yaml::Value) -> Option<String> {
    match value {
        serde_yaml::Value::String(text) => Some(text.clone()),
        serde_yaml::Value::Number(number) => Some(number.to_string()),
        serde_yaml::Value::Bool(flag) => Some(flag.to_string()),
        _ => None,
    }
}

fn yaml_mapping_entries(value: &serde_yaml::Value) -> Option<Vec<(String, String)>> {
    Some(
        value
            .as_mapping()?
            .iter()
            .filter_map(|(key, value)| Some((key.as_str()?.to_string(), yaml_value_text(value)?)))
            .collect(),
    )
}

/// The entries of a catalog in a YAML file: `catalog` (default) and every
/// `catalogs.<name>`. Anchored values and aliases resolve; a catalog
/// written inline (`catalog: { react: ^18.2.0 }`) is read, though it is not
/// edited.
pub fn yaml_catalogs(text: &str) -> Vec<(String, Vec<(String, String)>)> {
    let lines: Vec<&str> = text.lines().collect();
    let anchors = yaml_anchors(&lines);
    let mut found = Vec::new();
    if let Some(block) = find_block(&lines, None, "catalog") {
        found.push((
            "default".to_string(),
            block_entries(&lines, &block, &anchors),
        ));
    }
    if let Some(catalogs) = find_block(&lines, None, "catalogs") {
        if let Some(indent) = catalogs.entry_indent {
            for i in catalogs.start..catalogs.end {
                let line = lines[i];
                if is_blank_or_comment(line) || line_indent(line) != indent {
                    continue;
                }
                if let Some(name) = block_key(line) {
                    if let Some(block) = find_block(&lines, Some(&catalogs), &name) {
                        found.push((name, block_entries(&lines, &block, &anchors)));
                    }
                }
            }
        }
    }
    // Catalogs written inline: a YAML parser reads them.
    if let Ok(mut document) = serde_yaml::from_str::<serde_yaml::Value>(text) {
        let _ = document.apply_merge();
        let mut inline = Vec::new();
        if let Some(entries) = document.get("catalog").and_then(yaml_mapping_entries) {
            inline.push(("default".to_string(), entries));
        }
        if let Some(named) = document.get("catalogs").and_then(|v| v.as_mapping()) {
            for (name, catalog) in named {
                if let (Some(name), Some(entries)) = (name.as_str(), yaml_mapping_entries(catalog))
                {
                    inline.push((name.to_string(), entries));
                }
            }
        }
        for (name, entries) in inline {
            if !found.iter().any(|(known, _)| *known == name) {
                found.push((name, entries));
            }
        }
    }
    found
}

/// The entries of the block mapping at `path` (keys from the top level),
/// aliases resolved; empty when there is none.
pub fn yaml_entries(text: &str, path: &[&str]) -> Vec<(String, String)> {
    let lines: Vec<&str> = text.lines().collect();
    match path_block(&lines, path) {
        Some(block) => block_entries(&lines, &block, &yaml_anchors(&lines)),
        None => Vec::new(),
    }
}

/// The `packages` globs of a pnpm-workspace.yaml.
pub fn yaml_list(text: &str, key: &str) -> Vec<String> {
    let lines: Vec<&str> = text.lines().collect();
    let Some(block) = find_block(&lines, None, key) else {
        return Vec::new();
    };
    (block.start..block.end)
        .filter_map(|i| {
            let item = lines[i].trim().strip_prefix("- ")?;
            Some(scalar(item))
        })
        .collect()
}

fn join_lines(text: &str, lines: &[String]) -> String {
    let nl = newline(text);
    let mut joined = lines.join(nl);
    if text.ends_with('\n') {
        joined.push_str(nl);
    }
    joined
}

/// The line of `name` among a block's entries: its index, indent and value.
fn find_entry(lines: &[&str], block: &Block, name: &str) -> Option<(usize, usize, String)> {
    (block.start..block.end).find_map(|i| {
        if Some(line_indent(lines[i])) != block.entry_indent {
            return None;
        }
        let (indent, key, value) = entry(lines[i])?;
        (key == name).then_some((i, indent, value))
    })
}

/// Set `name` in a block mapping to `range` (added when missing). An
/// anchored value keeps its anchor, so its aliases follow it; an alias whose
/// anchor already has `range` is left, and otherwise becomes `range`.
fn map_set(text: &str, block: &Block, name: &str, range: &str) -> (String, Option<String>) {
    let lines: Vec<&str> = text.lines().collect();
    let mut out: Vec<String> = lines.iter().map(|l| l.to_string()).collect();
    if let Some((i, _, value)) = find_entry(&lines, block, name) {
        let line = lines[i];
        let value_start = line.trim_end().len() - value.len();
        let anchors = yaml_anchors(&lines);
        let old = resolve_value(&value, &anchors);
        let (prefix, scalar_text, comment) = match alias(&value) {
            Some(anchor) => {
                if old.as_deref() == Some(range) {
                    return (text.to_string(), old);
                }
                let after = value.trim_start()[1 + anchor.len()..].to_string();
                (String::new(), None, after)
            }
            None => {
                let (_, body) = split_anchor(&value);
                let prefix = value[..value.len() - body.len()].to_string();
                let (scalar_text, comment) = split_comment(body);
                (prefix, Some(scalar_text.to_string()), comment.to_string())
            }
        };
        out[i] = format!(
            "{}{prefix}{}{comment}",
            &line[..value_start],
            yaml_scalar(range, scalar_text.as_deref())
        );
        return (join_lines(text, &out), old);
    }
    let indent = " ".repeat(block.entry_indent.unwrap_or(block.indent + 2));
    out.insert(
        block.end,
        format!("{indent}{}: {}", yaml_key(name), yaml_scalar(range, None)),
    );
    (join_lines(text, &out), None)
}

/// Remove `name` from a block mapping. When its value is anchored and
/// aliases use the anchor, the first of them takes the anchor and the value.
fn map_remove(text: &str, block: &Block, name: &str) -> (String, Option<String>) {
    let lines: Vec<&str> = text.lines().collect();
    let Some((i, _, value)) = find_entry(&lines, block, name) else {
        return (text.to_string(), None);
    };
    let anchors = yaml_anchors(&lines);
    let old = resolve_value(&value, &anchors);
    let mut out: Vec<String> = lines.iter().map(|l| l.to_string()).collect();
    if let (Some(anchor), body) = split_anchor(&value) {
        let (scalar_text, _) = split_comment(body);
        let heir = (i + 1..lines.len()).find_map(|j| {
            let (_, _, value) = entry(lines[j])?;
            (alias(&value) == Some(anchor)).then_some((j, value))
        });
        if let Some((j, value)) = heir {
            let line = lines[j];
            let value_start = line.trim_end().len() - value.len();
            let after = &value.trim_start()[1 + anchor.len()..];
            out[j] = format!("{}&{anchor} {scalar_text}{after}", &line[..value_start]);
        }
    }
    out.remove(i);
    (join_lines(text, &out), old)
}

/// The byte span of an entry line's key, quotes included.
fn key_span(line: &str) -> Option<(usize, usize)> {
    let indent = line_indent(line);
    let content = &line[indent..];
    let end = match content.chars().next()? {
        q @ ('\'' | '"') => content[1..].find(q)? + 2,
        _ => content.find(':')?,
    };
    Some((indent, indent + content[..end].trim_end().len()))
}

/// Rename `from` to `to` in a block mapping, setting its value to `value`
/// when given. When `to` is there too, `from` is removed and `to` keeps its
/// value, or gets `value`.
fn map_rename(
    text: &str,
    block: &Block,
    from: &str,
    to: &str,
    value: Option<&str>,
) -> (String, Option<String>) {
    let lines: Vec<&str> = text.lines().collect();
    let Some((i, _, _)) = find_entry(&lines, block, from) else {
        return (text.to_string(), None);
    };
    if from != to && find_entry(&lines, block, to).is_some() {
        let (removed, old) = map_remove(text, block, from);
        let edited = match value {
            Some(value) => {
                // The block lost a line.
                let block = Block {
                    end: block.end - 1,
                    ..*block
                };
                map_set(&removed, &block, to, value).0
            }
            None => removed,
        };
        return (edited, old);
    }
    let Some((start, end)) = key_span(lines[i]) else {
        return (text.to_string(), None);
    };
    let mut out: Vec<String> = lines.iter().map(|l| l.to_string()).collect();
    out[i] = format!("{}{}{}", &lines[i][..start], yaml_key(to), &lines[i][end..]);
    let renamed = join_lines(text, &out);
    match value {
        Some(value) => map_set(&renamed, block, to, value),
        None => {
            let lines: Vec<&str> = renamed.lines().collect();
            let old = find_entry(&lines, block, to)
                .and_then(|(_, _, value)| resolve_value(&value, &yaml_anchors(&lines)));
            (renamed, old)
        }
    }
}

/// Set `name` in a YAML catalog to `range` (added when missing). Returns the
/// new text and the old range. An anchored entry keeps its anchor, so the
/// entries that alias it follow; an alias whose anchor has another range
/// becomes the range itself.
pub fn yaml_catalog_set(
    text: &str,
    catalog: &str,
    name: &str,
    range: &str,
) -> Result<(String, Option<String>), String> {
    let lines: Vec<&str> = text.lines().collect();
    let block = catalog_block(&lines, catalog).ok_or_else(|| {
        format!("no catalog '{catalog}' (or it is written inline, which is not edited)")
    })?;
    Ok(map_set(text, &block, name, range))
}

/// Remove `name` from a YAML catalog. Returns the new text and the old range.
pub fn yaml_catalog_remove(
    text: &str,
    catalog: &str,
    name: &str,
) -> Result<(String, Option<String>), String> {
    let lines: Vec<&str> = text.lines().collect();
    let Some(block) = catalog_block(&lines, catalog) else {
        return Ok((text.to_string(), None));
    };
    Ok(map_remove(text, &block, name))
}

/// Set `key` in the block mapping at `path` to `value`. Returns the new
/// text and the old value; an error when there is no such block mapping.
pub fn yaml_set(
    text: &str,
    path: &[&str],
    key: &str,
    value: &str,
) -> Result<(String, Option<String>), String> {
    let lines: Vec<&str> = text.lines().collect();
    let block = path_block(&lines, path).ok_or_else(|| {
        format!(
            "no '{}' (or it is written inline, which is not edited)",
            path.join(".")
        )
    })?;
    Ok(map_set(text, &block, key, value))
}

/// Remove `key` from the block mapping at `path`.
pub fn yaml_remove(text: &str, path: &[&str], key: &str) -> (String, Option<String>) {
    let lines: Vec<&str> = text.lines().collect();
    match path_block(&lines, path) {
        Some(block) => map_remove(text, &block, key),
        None => (text.to_string(), None),
    }
}

/// Rename `from` to `to` in the block mapping at `path`, setting its value
/// to `value` when given; as [`json_rename`] when `to` is there too.
pub fn yaml_rename(
    text: &str,
    path: &[&str],
    from: &str,
    to: &str,
    value: Option<&str>,
) -> (String, Option<String>) {
    let lines: Vec<&str> = text.lines().collect();
    match path_block(&lines, path) {
        Some(block) => map_rename(text, &block, from, to, value),
        None => (text.to_string(), None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PACKAGE: &str = "{\n  \"name\": \"app\",\n  \"dependencies\": {\n    \"left-pad\": \"^1.0.0\",\n    \"react\": \"^18.2.0\"\n  },\n  \"devDependencies\": {\n    \"typescript\": \"^5.0.0\"\n  }\n}\n";

    #[test]
    fn setting_a_value_touches_only_the_value() {
        let (text, old) = json_set(PACKAGE, &["dependencies"], "react", "^19.0.0", &[]).unwrap();
        assert_eq!(old.as_deref(), Some("^18.2.0"));
        assert_eq!(text, PACKAGE.replace("^18.2.0", "^19.0.0"));
    }

    #[test]
    fn a_new_key_goes_in_sorted_position() {
        let (text, old) = json_set(PACKAGE, &["dependencies"], "moment", "^2.29.4", &[]).unwrap();
        assert_eq!(old, None);
        assert_eq!(
            text,
            PACKAGE.replace(
                "\"react\": \"^18.2.0\"",
                "\"moment\": \"^2.29.4\",\n    \"react\": \"^18.2.0\""
            )
        );
        let (text, _) = json_set(PACKAGE, &["dependencies"], "zod", "^3.0.0", &[]).unwrap();
        assert!(
            text.contains("\"react\": \"^18.2.0\",\n    \"zod\": \"^3.0.0\"\n  },"),
            "{text}"
        );
        let (text, _) = json_set(PACKAGE, &["dependencies"], "a", "1", &[]).unwrap();
        assert!(
            text.contains("{\n    \"a\": \"1\",\n    \"left-pad\""),
            "{text}"
        );
    }

    #[test]
    fn an_unsorted_object_gets_new_keys_last() {
        let text = "{\n  \"dependencies\": {\n    \"z\": \"1\",\n    \"a\": \"1\"\n  }\n}";
        let (text, _) = json_set(text, &["dependencies"], "m", "2", &[]).unwrap();
        assert_eq!(text, "{\n  \"dependencies\": {\n    \"z\": \"1\",\n    \"a\": \"1\",\n    \"m\": \"2\"\n  }\n}");
    }

    #[test]
    fn a_missing_section_is_created_after_the_named_ones() {
        let text = "{\n  \"name\": \"app\",\n  \"dependencies\": {\n    \"a\": \"1\"\n  },\n  \"scripts\": {}\n}\n";
        let (text, _) = json_set(
            text,
            &["devDependencies"],
            "vitest",
            "^3.0.0",
            &["dependencies"],
        )
        .unwrap();
        assert_eq!(
            text,
            "{\n  \"name\": \"app\",\n  \"dependencies\": {\n    \"a\": \"1\"\n  },\n  \"devDependencies\": {\n    \"vitest\": \"^3.0.0\"\n  },\n  \"scripts\": {}\n}\n"
        );
    }

    #[test]
    fn an_empty_section_gets_its_first_key_on_its_own_line() {
        let text = "{\n  \"dependencies\": {}\n}\n";
        let (text, _) = json_set(text, &["dependencies"], "a", "1", &[]).unwrap();
        assert_eq!(text, "{\n  \"dependencies\": {\n    \"a\": \"1\"\n  }\n}\n");
    }

    #[test]
    fn removing_keeps_commas_right() {
        let (text, old) = json_remove(PACKAGE, &["dependencies"], "left-pad").unwrap();
        assert_eq!(old.as_deref(), Some("^1.0.0"));
        assert!(
            text.contains("\"dependencies\": {\n    \"react\": \"^18.2.0\"\n  },"),
            "{text}"
        );
        let (text, _) = json_remove(PACKAGE, &["dependencies"], "react").unwrap();
        assert!(
            text.contains("\"dependencies\": {\n    \"left-pad\": \"^1.0.0\"\n  },"),
            "{text}"
        );
        let (text, _) = json_remove(PACKAGE, &["devDependencies"], "typescript").unwrap();
        assert!(text.contains("\"devDependencies\": {}\n}"), "{text}");
        assert!(serde_json::from_str::<serde_json::Value>(&text).is_ok());
    }

    #[test]
    fn renaming_keeps_sorted_objects_sorted() {
        let (text, old) = json_rename(
            PACKAGE,
            &["dependencies"],
            "react",
            "preact",
            Some("^10.0.0"),
        )
        .unwrap();
        assert_eq!(old.as_deref(), Some("^18.2.0"));
        assert!(
            text.contains("\"left-pad\": \"^1.0.0\",\n    \"preact\": \"^10.0.0\"\n"),
            "{text}"
        );
        let (text, _) = json_rename(PACKAGE, &["dependencies"], "react", "a-react", None).unwrap();
        assert!(
            text.contains("{\n    \"a-react\": \"^18.2.0\",\n    \"left-pad\": \"^1.0.0\"\n  }"),
            "{text}"
        );
    }

    #[test]
    fn crlf_and_tabs_are_kept() {
        let text = "{\r\n\t\"dependencies\": {\r\n\t\t\"a\": \"1\"\r\n\t}\r\n}\r\n";
        let (text, _) = json_set(text, &["dependencies"], "b", "2", &[]).unwrap();
        assert_eq!(
            text,
            "{\r\n\t\"dependencies\": {\r\n\t\t\"a\": \"1\",\r\n\t\t\"b\": \"2\"\r\n\t}\r\n}\r\n"
        );
    }

    #[test]
    fn nested_objects_are_found() {
        let text = "{\n  \"workspaces\": {\n    \"packages\": [\"packages/*\"],\n    \"catalog\": {\n      \"react\": \"^18.2.0\"\n    }\n  }\n}\n";
        let (text, old) =
            json_set(text, &["workspaces", "catalog"], "react", "^19.0.0", &[]).unwrap();
        assert_eq!(old.as_deref(), Some("^18.2.0"));
        assert!(text.contains("\"react\": \"^19.0.0\""));
        assert_eq!(
            json_entries(&text, &["workspaces", "catalog"]).unwrap(),
            [("react".to_string(), "^19.0.0".to_string())]
        );
    }

    const WORKSPACE: &str = "packages:\n  - packages/*\n  - '!packages/old'\n\ncatalog:\n  react: ^18.2.0\n  '@types/node': \"^22.0.0\" # pinned\n\ncatalogs:\n  react17:\n    react: ^17.0.2\n  legacy:\n    moment: 2.29.4\n";

    #[test]
    fn yaml_catalogs_and_lists_are_read() {
        assert_eq!(
            yaml_list(WORKSPACE, "packages"),
            ["packages/*", "!packages/old"]
        );
        let catalogs = yaml_catalogs(WORKSPACE);
        assert_eq!(
            catalogs,
            [
                (
                    "default".to_string(),
                    vec![
                        ("react".to_string(), "^18.2.0".to_string()),
                        ("@types/node".to_string(), "^22.0.0".to_string())
                    ]
                ),
                (
                    "react17".to_string(),
                    vec![("react".to_string(), "^17.0.2".to_string())]
                ),
                (
                    "legacy".to_string(),
                    vec![("moment".to_string(), "2.29.4".to_string())]
                ),
            ]
        );
    }

    #[test]
    fn a_yaml_catalog_entry_keeps_its_quotes_and_comment() {
        let (text, old) = yaml_catalog_set(WORKSPACE, "default", "@types/node", "^24.0.0").unwrap();
        assert_eq!(old.as_deref(), Some("^22.0.0"));
        assert!(
            text.contains("  '@types/node': \"^24.0.0\" # pinned\n"),
            "{text}"
        );
        let (text, old) = yaml_catalog_set(WORKSPACE, "react17", "react", "^17.0.3").unwrap();
        assert_eq!(old.as_deref(), Some("^17.0.2"));
        assert!(text.contains("  react17:\n    react: ^17.0.3\n"), "{text}");
        let (text, _) = yaml_catalog_set(WORKSPACE, "default", "react-dom", "^18.2.0").unwrap();
        assert!(
            text.contains(
                "  '@types/node': \"^22.0.0\" # pinned\n  react-dom: ^18.2.0\n\ncatalogs:"
            ),
            "{text}"
        );
        let (text, _) = yaml_catalog_set(WORKSPACE, "legacy", "x", "*").unwrap();
        assert!(text.ends_with("    moment: 2.29.4\n    x: '*'\n"), "{text}");
        let (text, old) = yaml_catalog_remove(WORKSPACE, "default", "react").unwrap();
        assert_eq!(old.as_deref(), Some("^18.2.0"));
        assert!(text.contains("catalog:\n  '@types/node'"), "{text}");
    }

    #[test]
    fn renaming_onto_a_declared_name_never_writes_it_twice() {
        let text = "{\n  \"dependencies\": {\n    \"react-router\": \"^6.20.0\",\n    \"react-router-dom\": \"^6.20.0\"\n  }\n}\n";
        let (edited, old) = json_rename(
            text,
            &["dependencies"],
            "react-router-dom",
            "react-router",
            Some("^7.0.0"),
        )
        .unwrap();
        assert_eq!(old.as_deref(), Some("^6.20.0"));
        assert_eq!(
            edited,
            "{\n  \"dependencies\": {\n    \"react-router\": \"^7.0.0\"\n  }\n}\n"
        );
        // Without a range, the declaration already there keeps its own.
        let text = text.replace(
            "\"react-router\": \"^6.20.0\"",
            "\"react-router\": \"^7.1.0\"",
        );
        let (edited, _) = json_rename(
            &text,
            &["dependencies"],
            "react-router-dom",
            "react-router",
            None,
        )
        .unwrap();
        assert_eq!(
            edited,
            "{\n  \"dependencies\": {\n    \"react-router\": \"^7.1.0\"\n  }\n}\n"
        );
    }

    #[test]
    fn a_byte_order_mark_is_read_past_and_kept() {
        let text = format!("{BOM}{PACKAGE}");
        let (edited, old) = json_set(&text, &["dependencies"], "react", "^19.0.0", &[]).unwrap();
        assert_eq!(old.as_deref(), Some("^18.2.0"));
        assert_eq!(
            edited,
            format!("{BOM}{}", PACKAGE.replace("^18.2.0", "^19.0.0"))
        );
        assert_eq!(json_entries(&text, &["devDependencies"]).unwrap().len(), 1);
    }

    const ANCHORED: &str = "catalog:\n  react: &react ^18.2.0 # shared\n  react-dom: *react\n  '@types/react': \"^18.2.0\"\n";

    #[test]
    fn yaml_anchors_and_aliases_resolve() {
        assert_eq!(
            yaml_catalogs(ANCHORED),
            [(
                "default".to_string(),
                vec![
                    ("react".to_string(), "^18.2.0".to_string()),
                    ("react-dom".to_string(), "^18.2.0".to_string()),
                    ("@types/react".to_string(), "^18.2.0".to_string()),
                ]
            )]
        );
    }

    #[test]
    fn setting_an_anchored_entry_keeps_the_anchor_so_aliases_follow() {
        let (text, old) = yaml_catalog_set(ANCHORED, "default", "react", "^19.0.0").unwrap();
        assert_eq!(old.as_deref(), Some("^18.2.0"));
        assert_eq!(
            text,
            ANCHORED.replace("&react ^18.2.0 # shared", "&react ^19.0.0 # shared")
        );
        assert_eq!(yaml_catalogs(&text)[0].1[1].1, "^19.0.0");
        // The alias already has the range: nothing to change.
        let (again, old) = yaml_catalog_set(&text, "default", "react-dom", "^19.0.0").unwrap();
        assert_eq!(
            (again.as_str(), old.as_deref()),
            (text.as_str(), Some("^19.0.0"))
        );
        // Another range for the alias alone: it becomes that range.
        let (text, old) = yaml_catalog_set(ANCHORED, "default", "react-dom", "^18.3.0").unwrap();
        assert_eq!(old.as_deref(), Some("^18.2.0"));
        assert!(
            text.contains("  react: &react ^18.2.0 # shared\n  react-dom: ^18.3.0\n"),
            "{text}"
        );
        // Removing the anchored entry hands the anchor to its first alias.
        let (text, old) = yaml_catalog_remove(ANCHORED, "default", "react").unwrap();
        assert_eq!(old.as_deref(), Some("^18.2.0"));
        assert_eq!(
            text,
            "catalog:\n  react-dom: &react ^18.2.0\n  '@types/react': \"^18.2.0\"\n"
        );
    }

    #[test]
    fn an_inline_yaml_catalog_is_read() {
        let text = "packages:\n  - packages/*\ncatalog: { react: ^18.2.0 }\ncatalogs:\n  legacy: { moment: \"2.29.4\" }\n";
        assert_eq!(
            yaml_catalogs(text),
            [
                (
                    "default".to_string(),
                    vec![("react".to_string(), "^18.2.0".to_string())]
                ),
                (
                    "legacy".to_string(),
                    vec![("moment".to_string(), "2.29.4".to_string())]
                ),
            ]
        );
        assert!(yaml_catalog_set(text, "default", "react", "^19.0.0").is_err());
    }

    #[test]
    fn yaml_mappings_are_set_removed_and_renamed_in_place() {
        let text = "overrides:\n  react: ^18.2.0\n  \"foo@1>react\": 18.2.0 # pinned\nonlyBuiltDependencies:\n  - esbuild\n";
        assert_eq!(
            yaml_entries(text, &["overrides"]),
            [
                ("react".to_string(), "^18.2.0".to_string()),
                ("foo@1>react".to_string(), "18.2.0".to_string())
            ]
        );
        let (edited, old) = yaml_set(text, &["overrides"], "react", "^19.0.0").unwrap();
        assert_eq!(old.as_deref(), Some("^18.2.0"));
        assert_eq!(edited, text.replace("react: ^18.2.0", "react: ^19.0.0"));
        let (edited, _) = yaml_remove(text, &["overrides"], "react");
        assert_eq!(edited, text.replace("  react: ^18.2.0\n", ""));
        let (edited, _) = yaml_rename(text, &["overrides"], "react", "preact", Some("^10.0.0"));
        assert_eq!(edited, text.replace("react: ^18.2.0", "preact: ^10.0.0"));
        let (edited, _) = yaml_rename(text, &["overrides"], "react", "foo@1>react", None);
        assert_eq!(
            edited,
            "overrides:\n  \"foo@1>react\": 18.2.0 # pinned\nonlyBuiltDependencies:\n  - esbuild\n"
        );
    }
}

#[cfg(test)]
mod rename_spec {
    use super::*;

    /// Renaming onto a name that is already there removes only the old
    /// key's line, so a value written on the next line is left behind and
    /// the YAML no longer parses. Fails until `map_remove` removes the
    /// whole entry.
    #[test]
    fn renaming_onto_an_existing_key_leaves_valid_yaml_when_the_value_is_on_its_own_line() {
        let text = "overrides:\n  a:\n    ^2.0.0\n  b: ^1.0.0\nafter: 1\n";
        let (renamed, _) = yaml_rename(text, &["overrides"], "a", "b", Some("^3.0.0"));
        assert_eq!(renamed, "overrides:\n  b: ^3.0.0\nafter: 1\n");
    }
}
