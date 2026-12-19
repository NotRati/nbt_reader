use std::io::{Cursor, Read};

#[derive(Debug)]
#[allow(dead_code)]
pub struct NamedTag {
    pub name: String,
    pub tag: Tag,
}

#[derive(Debug)]
#[allow(dead_code)]
pub enum ParseError {
    InvalidTag(u8),
    InvalidLength(i32),
    InvalidRoot,
    UnexpectedEof,
    InvalidUtf8,
}

#[derive(Debug)]
#[allow(dead_code)]
pub enum Tag {
    TagEnd,
    TagByte(i8),
    TagShort(i16),
    TagInt(i32),
    TagLong(i64),
    TagFloat(f32),
    TagDouble(f64),
    TagByteArray(Vec<i8>),
    TagString(String),
    TagList(Vec<Tag>),
    TagCompound(Vec<NamedTag>),
    TagIntArray(Vec<i32>),
    TagLongArray(Vec<i64>),
}

fn read_bytes(n: usize, c: &mut Cursor<&[u8]>) -> Result<Vec<u8>, ParseError> {
    let mut a = vec![0u8; n];
    c.read_exact(&mut a)
        .map_err(|_| ParseError::UnexpectedEof)?;
    Ok(a)
}

fn read_i32(c: &mut Cursor<&[u8]>) -> Result<i32, ParseError> {
    let mut b = [0u8; 4];

    c.read_exact(&mut b)
        .map_err(|_| ParseError::UnexpectedEof)?;

    Ok(i32::from_be_bytes(b.try_into().unwrap()))
}

fn read_i64(c: &mut Cursor<&[u8]>) -> Result<i64, ParseError> {
    let mut b = [0u8; 8];

    c.read_exact(&mut b)
        .map_err(|_| ParseError::UnexpectedEof)?;

    Ok(i64::from_be_bytes(b))
}

fn get_next_string(c: &mut Cursor<&[u8]>) -> Result<String, ParseError> {
    let bytes = read_bytes(2, c)?; // get length of name

    let name_n = u16::from_be_bytes(bytes.try_into().unwrap());
    let bytes = read_bytes(name_n as usize, c)?;

    String::from_utf8(bytes).map_err(|_| ParseError::InvalidUtf8)
}

fn parse_tag(cursor: &mut Cursor<&[u8]>) -> Result<NamedTag, ParseError> {
    let tag_id = read_bytes(1, cursor)?[0];

    if tag_id == 0 {
        return Ok(NamedTag {
            name: String::new(),
            tag: Tag::TagEnd,
        });
    }

    let name = get_next_string(cursor)?;
    let tag = parse_payload(tag_id, cursor)?;

    Ok(NamedTag { name, tag })
}

fn parse_payload(tag_id: u8, cursor: &mut Cursor<&[u8]>) -> Result<Tag, ParseError> {
    match tag_id {
        0x00 => Ok(Tag::TagEnd),

        0x01 => Ok(Tag::TagByte(read_bytes(1, cursor)?[0] as i8)),

        0x02 => {
            let bytes = read_bytes(2, cursor)?;
            Ok(Tag::TagShort(i16::from_be_bytes(bytes.try_into().unwrap())))
        }

        0x03 => Ok(Tag::TagInt(read_i32(cursor)?)),

        0x04 => Ok(Tag::TagLong(read_i64(cursor)?)),

        0x05 => {
            let bytes = read_bytes(4, cursor)?;
            Ok(Tag::TagFloat(f32::from_be_bytes(bytes.try_into().unwrap())))
        }

        0x06 => {
            let bytes = read_bytes(8, cursor)?;
            Ok(Tag::TagDouble(f64::from_be_bytes(
                bytes.try_into().unwrap(),
            )))
        }

        0x07 => {
            let length = read_i32(cursor)?;

            if length < 0 {
                return Err(ParseError::InvalidLength(length));
            }

            let bytes = read_bytes(length as usize, cursor)?;

            Ok(Tag::TagByteArray(
                bytes.into_iter().map(|b| b as i8).collect(),
            ))
        }

        0x08 => Ok(Tag::TagString(get_next_string(cursor)?)),

        0x09 => {
            let tag_id = read_bytes(1, cursor)?[0];
            let n = read_i32(cursor)?;

            if n < 0 {
                return Err(ParseError::InvalidLength(n));
            }

            let mut elements = Vec::new();

            for _ in 0..n {
                elements.push(parse_payload(tag_id, cursor)?);
            }

            Ok(Tag::TagList(elements))
        }
        0x0A => {
            let mut tags = Vec::new();

            loop {
                let tag = parse_tag(cursor)?;

                if matches!(tag.tag, Tag::TagEnd) {
                    break;
                }

                tags.push(tag);
            }

            Ok(Tag::TagCompound(tags))
        }
        0x0B => {
            let length = read_i32(cursor)?;

            if length < 0 {
                return Err(ParseError::InvalidLength(length));
            }

            let mut values = Vec::new();

            for _ in 0..length {
                values.push(read_i32(cursor)?);
            }

            Ok(Tag::TagIntArray(values))
        }

        0x0C => {
            let length = read_i32(cursor)?;

            if length < 0 {
                return Err(ParseError::InvalidLength(length));
            }

            let mut values = Vec::new();

            for _ in 0..length {
                values.push(read_i64(cursor)?);
            }

            Ok(Tag::TagLongArray(values))
        }

        _ => Err(ParseError::InvalidTag(tag_id)),
    }
}

pub fn parse(contents: &[u8]) -> Result<NamedTag, ParseError> {
    let mut cursor = Cursor::new(contents);

    let tag_id = read_bytes(1, &mut cursor)?[0];

    if tag_id != 0x0A {
        return Err(ParseError::InvalidRoot);
    }

    let name = get_next_string(&mut cursor)?;
    let tag = parse_payload(tag_id, &mut cursor)?;

    Ok(NamedTag { name, tag })
}
