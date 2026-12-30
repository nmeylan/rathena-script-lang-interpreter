use std::collections::HashSet;

/// A line of a script file, with the body of a script or of a function
pub(crate) struct Declaration<'a> {
    /// From 1
    pub line: usize,
    pub kind: DeclarationKind<'a>,
}

/// `location` is None for a floating npc: "-" instead of a map.
/// `B` is the body, or the index of its left curly in the line when only the header is read.
pub(crate) enum DeclarationKind<'a, B = Body<'a>> {
    Function { name: &'a str, body: B },
    /// `state` is the text after "script", e.g. "(CLOAKED)"
    Script { location: Option<Location<'a>>, state: &'a str, name: &'a str, sprite: &'a str, body: B },
    Duplicate { location: Option<Location<'a>>, source: &'a str, name: &'a str, sprite: &'a str },
    /// `items` is the text after the sprite, e.g. "yes,501:-1,502:50"
    Shop { location: Option<Location<'a>>, name: &'a str, sprite: &'a str, items: &'a str },
    MapLine,
    Unknown,
}

pub(crate) struct Location<'a> {
    pub map: &'a str,
    pub x: usize,
    pub y: usize,
    pub dir: usize,
}

/// From the left curly to the right curly. `column` is the column of the left curly in its line.
pub(crate) struct Body<'a> {
    pub column: usize,
    pub text: &'a str,
}

/// The text after the first "::", or the whole name
pub(crate) fn unique_name(name: &str) -> &str {
    name.split_once("::").map_or(name, |(_, unique_name)| unique_name)
}

/// The names of the scripts of all the files
#[derive(Default)]
pub(crate) struct UniqueNames(HashSet<String>);

impl UniqueNames {
    /// Gives the unique name of a script. An empty name, or a name that another script has, is replaced as in rAthena (npc_parsename).
    pub fn add(&mut self, name: &str, location: Option<&Location>) -> String {
        let position = location.map_or("-1_0_0".to_string(), |location| format!("{}_{}_{}", location.map, location.x, location.y));
        let mut name = unique_name(name).to_string();
        if name.is_empty() || name.contains("::") {
            name = format!("0_{}", position);
        }
        let mut index = 0;
        while !self.0.insert(name.clone()) {
            index += 1;
            name = format!("{}_{}", index, position);
        }
        name
    }
}

/// Splits a script file on tabs, as rAthena does (npc_parsesrcfile)
pub(crate) fn declarations(content: &str) -> Vec<Declaration<'_>> {
    let mut declarations = vec![];
    let mut line_number = 1;
    let mut counted_until = 0;
    let mut start = skip_space(content, 0);
    while start < content.len() {
        line_number += content.as_bytes()[counted_until..start].iter().filter(|byte| **byte == b'\n').count();
        counted_until = start;
        let line_end = content[start..].find('\n').map_or(content.len(), |index| start + index);
        let line = content[start..line_end].strip_suffix('\r').unwrap_or(&content[start..line_end]);
        let kind = declaration_kind(content, start, line);
        let end = match &kind {
            DeclarationKind::Function { body, .. } | DeclarationKind::Script { body, .. } => body_text_start(content, body) + body.text.len(),
            // One error for an unknown line with a body, not one for each line of the body
            DeclarationKind::Unknown => line.find('{').map_or(line_end, |curly| body_end(content, start + curly)),
            _ => line_end,
        };
        declarations.push(Declaration { line: line_number, kind });
        start = skip_space(content, end);
    }
    declarations
}

fn body_text_start(content: &str, body: &Body) -> usize {
    body.text.as_ptr() as usize - content.as_ptr() as usize
}

/// `start` is the index of `line` in `content`
fn declaration_kind<'a>(content: &'a str, start: usize, line: &'a str) -> DeclarationKind<'a> {
    match header_kind(line) {
        DeclarationKind::Function { name, body: curly } => DeclarationKind::Function { name, body: body(content, start + curly) },
        DeclarationKind::Script { location, state, name, sprite, body: curly } => DeclarationKind::Script { location, state, name, sprite, body: body(content, start + curly) },
        DeclarationKind::Duplicate { location, source, name, sprite } => DeclarationKind::Duplicate { location, source, name, sprite },
        DeclarationKind::Shop { location, name, sprite, items } => DeclarationKind::Shop { location, name, sprite, items },
        DeclarationKind::MapLine => DeclarationKind::MapLine,
        DeclarationKind::Unknown => DeclarationKind::Unknown,
    }
}

/// The kind of a line, with the index of the left curly of its body in the line: the body is not read
fn header_kind(line: &str) -> DeclarationKind<'_, usize> {
    let fields = line.splitn(4, '\t').collect::<Vec<&str>>();
    if fields.len() < 3 {
        return DeclarationKind::Unknown;
    }
    let (w1, w2, w3) = (fields[0], fields[1], fields[2]);
    if w2.eq_ignore_ascii_case("mapflag") {
        return DeclarationKind::MapLine;
    }
    let Some(w4) = fields.get(3).copied() else {
        return DeclarationKind::Unknown;
    };
    let w2_lowercase = w2.to_ascii_lowercase();
    if w2_lowercase.starts_with("warp") || ["monster", "boss_monster", "cashshop", "itemshop", "pointshop", "marketshop"].contains(&w2_lowercase.as_str()) {
        return DeclarationKind::MapLine;
    }
    let w4_start = w4.as_ptr() as usize - line.as_ptr() as usize;
    if w1.eq_ignore_ascii_case("function") {
        if w2_lowercase == "script" && w4.starts_with('{') {
            return DeclarationKind::Function { name: w3, body: w4_start };
        }
        return DeclarationKind::Unknown;
    }
    let location = if w1 == "-" {
        None
    } else {
        match location(w1) {
            Some(location) => Some(location),
            None => return DeclarationKind::Unknown,
        }
    };
    let sprite = &w4[..w4.find(|c: char| c.is_ascii_whitespace() || c == '/' || c == ',').unwrap_or(w4.len())];
    if w2_lowercase.starts_with("script") {
        // Spaces are accepted between the comma and the curly, rAthena accepts only ",{"
        let curly = w4.match_indices(',').find_map(|(comma, _)| {
            let after_comma = &w4[comma + 1..];
            let curly = comma + 1 + after_comma.len() - after_comma.trim_start_matches(' ').len();
            w4[curly..].starts_with('{').then_some(curly)
        });
        return match curly {
            Some(curly) => DeclarationKind::Script { location, state: &w2[6..], name: w3, sprite, body: w4_start + curly },
            None => DeclarationKind::Unknown,
        };
    }
    if let Some(source) = w2.strip_prefix("duplicate(") {
        return match source.strip_suffix(')') {
            Some(source) if !source.is_empty() => DeclarationKind::Duplicate { location, source, name: w3, sprite },
            _ => DeclarationKind::Unknown,
        };
    }
    if w2_lowercase == "shop" {
        // As rAthena: a comma after the sprite, an optional discount (yes, no, or a number as before), then at least one item
        let Some((_, items)) = w4.split_once(',') else {
            return DeclarationKind::Unknown;
        };
        let mut entries = items.split(',').peekable();
        // The spaces are kept, as rAthena does
        entries.next_if(|entry| !entry.contains(':') && (entry.eq_ignore_ascii_case("yes") || entry.eq_ignore_ascii_case("no") || entry.parse::<i32>().is_ok()));
        if entries.peek().is_none() || !entries.all(|entry| shop_item(entry).is_some()) {
            return DeclarationKind::Unknown;
        }
        return DeclarationKind::Shop { location, name: w3, sprite, items };
    }
    DeclarationKind::Unknown
}

/// Item and price of a shop entry "item:price". As rAthena's sscanf, spaces before each number are accepted and what follows the price is ignored, e.g. a comment.
pub(crate) fn shop_item(entry: &str) -> Option<(i32, i32)> {
    let (item, price) = entry.split_once(':')?;
    let price = price.trim_start();
    let price_end = price.char_indices().find(|(index, c)| !(c.is_ascii_digit() || (*index == 0 && *c == '-'))).map_or(price.len(), |(index, _)| index);
    Some((item.trim_start().parse().ok()?, price[..price_end].parse().ok()?))
}

/// "map,x,y,dir". What follows dir is ignored, as in rAthena.
fn location(w1: &str) -> Option<Location<'_>> {
    let mut parts = w1.split(',');
    let map = parts.next()?;
    let mut number = || parts.next().and_then(|part| part.trim().parse::<usize>().ok());
    Some(Location { map, x: number()?, y: number()?, dir: number()? })
}

/// `curly` is the index of the left curly in `content`
fn body(content: &str, curly: usize) -> Body<'_> {
    let line_start = content[..curly].rfind('\n').map_or(0, |index| index + 1);
    Body { column: content[line_start..curly].chars().count(), text: &content[curly..body_end(content, curly)] }
}

/// Index after the right curly that matches the left curly at `start`, as npc_skip_script.
/// Without this right curly, the body ends at the next line that is a function or script header, or at the end of the file.
fn body_end(content: &str, start: usize) -> usize {
    let bytes = content.as_bytes();
    let mut curly_count = 1;
    let mut index = start;
    while curly_count > 0 {
        let previous = index;
        index = skip_space(content, index + 1);
        if index >= bytes.len() {
            return bytes.len();
        }
        if bytes[previous + 1..index].contains(&b'\n') && is_header(content, index) {
            return index;
        }
        match bytes[index] {
            b'}' => curly_count -= 1,
            b'{' => curly_count += 1,
            b'"' => index = string_end(bytes, index),
            _ => {}
        }
    }
    index + 1
}

/// Whether the line at `start` is a function or script header
fn is_header(content: &str, start: usize) -> bool {
    let line_end = content[start..].find('\n').map_or(content.len(), |index| start + index);
    let line = content[start..line_end].strip_suffix('\r').unwrap_or(&content[start..line_end]);
    matches!(header_kind(line), DeclarationKind::Function { .. } | DeclarationKind::Script { .. })
}

/// Index of the right quote of the string at `start`, or of the last byte before the end of the line: a string ends at the end of the line
fn string_end(bytes: &[u8], start: usize) -> usize {
    let mut index = start + 1;
    while index < bytes.len() && bytes[index] != b'"' && bytes[index] != b'\n' {
        if bytes[index] == b'\\' {
            index += 1; // escape sequence
        }
        index += 1;
    }
    if index < bytes.len() && bytes[index] == b'"' { index } else { index.min(bytes.len()) - 1 }
}

/// Index after the spaces, // and /* */ comments at `start`
fn skip_space(content: &str, start: usize) -> usize {
    let bytes = content.as_bytes();
    let mut index = start;
    loop {
        while index < bytes.len() && matches!(bytes[index], b' ' | b'\t' | b'\n' | b'\r' | 0x0B | 0x0C) {
            index += 1;
        }
        if bytes[index..].starts_with(b"//") {
            while index < bytes.len() && bytes[index] != b'\n' {
                index += 1;
            }
        } else if bytes[index..].starts_with(b"/*") {
            index = bytes[index + 2..].windows(2).position(|window| window == b"*/").map_or(bytes.len(), |position| index + 2 + position + 2);
        } else {
            return index;
        }
    }
}
