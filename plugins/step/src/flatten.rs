//! Prepares STEP text for foxtrot's parser.

/// Removes comments and whitespace outside strings (foxtrot's own `strip_flatten` also eats the
/// spaces inside names), and spells the logical "unknown" `.U.` as `.UNKNOWN.`, the only form
/// foxtrot's parser accepts.
pub fn flatten(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len());
    let mut in_string = false;
    let mut i = 0;
    while i < data.len() {
        let c = data[i];
        if in_string {
            if c == b'\'' {
                in_string = false;
            }
            if c != b'\n' && c != b'\r' {
                out.push(c);
            }
        } else if c == b'\'' {
            in_string = true;
            out.push(c);
        } else if c == b'/' && data.get(i + 1) == Some(&b'*') {
            i = data[i + 2..]
                .windows(2)
                .position(|w| w == b"*/")
                .map_or(data.len(), |p| i + 2 + p + 1);
        } else if c == b'.' && data[i..].starts_with(b".U.") {
            out.extend_from_slice(b".UNKNOWN.");
            i += 2;
        } else if !c.is_ascii_whitespace() {
            out.push(c);
        }
        i += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn keeps_names_and_spells_unknown() {
        let s = b"#1 = PRODUCT ( 'Post (2)' , /* note */ 'x' ) ;\n#2=B(.F., .U.,'a.U.b');";
        assert_eq!(
            String::from_utf8(super::flatten(s)).unwrap(),
            "#1=PRODUCT('Post (2)','x');#2=B(.F.,.UNKNOWN.,'a.U.b');"
        );
    }
}
