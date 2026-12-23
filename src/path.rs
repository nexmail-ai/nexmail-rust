/// One piece of a URL path, escaped so that an ID holding `/` or `?` stays one piece.
pub(crate) fn segment(id: &str) -> String {
    // Dots alone mean "this folder" and "the one above", even escaped once.
    if id == "." || id == ".." {
        return id.replace('.', "%252E");
    }
    id.bytes()
        .fold(String::with_capacity(id.len()), |mut out, b| {
            match b {
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'~' | b'.' => {
                    out.push(b as char)
                }
                _ => out.push_str(&format!("%{b:02X}")),
            }
            out
        })
}
