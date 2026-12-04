use std::io::{Read, Write};

use crate::compression::C_BUF_SIZE;

struct TokenLz77 {
    distance: u16,
    len: u8,
    byte: u8,
}

impl TokenLz77 {
    fn encode(&self) -> [u8; 4] {
        let distance = self.distance.to_le_bytes();
        [distance[0], distance[1], self.len, self.byte]
    }
    #[allow(unused)] // Remove when used
    fn decode(bytes: [u8; 4]) -> Self {
        Self {
            distance: u16::from_le_bytes([bytes[0], bytes[1]]),
            len: bytes[2],
            byte: bytes[3],
        }
    }
}

pub fn compress<R: Read, W: Write>(input: &mut R, output: &mut W) -> anyhow::Result<()> {
    let mut buf = [0u8; C_BUF_SIZE];
    let mut gotten: Vec<u8> = Vec::new();
    let mut actual: Vec<u8> = Vec::new();

    loop {
        let bytes_buffed = input.read(&mut buf)?;
        if bytes_buffed == 0 {
            break;
        }

        for &byte in &buf[..bytes_buffed] {
            gotten.push(byte);
            actual.push(byte);
            let (is_contained, position) = list_contains(&gotten, &actual);
            let len = actual.len();

            match is_contained {
                true if is_profitable(len) => {
                    let token = TokenLz77 {
                        distance: position as u16,
                        len: len as u8,
                        byte,
                    };

                    output.write_all(&token.encode())?;
                    actual.clear();
                }
                true => {}
                false => {
                    for &b in &actual {
                        output.write_all(
                            &TokenLz77 {
                                distance: 0,
                                len: 0,
                                byte: b,
                            }
                            .encode(),
                        )?;
                    }
                    actual.clear();
                }
            }
        }
        gotten.clear();
        actual.clear();
    }

    output.flush()?;
    Ok(())
}

fn list_contains(list: &[u8], token: &[u8]) -> (bool, usize) {
    if token.is_empty() || list.len() < token.len() {
        return (false, 0);
    }

    match list
        .windows(token.len())
        .rposition(|window| window == token)
    {
        Some(start) => (true, list.len() - start),
        None => (false, 0),
    }
}

/// proffit = (len + 1) - 4
fn is_profitable(len: usize) -> bool {
    len >= 10
}

#[test]
fn token_serialization() {
    let token = TokenLz77 {
        distance: 300,
        len: 200,
        byte: 42,
    };

    let encoded = token.encode();
    let decoded = TokenLz77::decode(encoded);

    assert_eq!(decoded.distance, token.distance);
    assert_eq!(decoded.len, token.len);
    assert_eq!(decoded.byte, token.byte);
}

#[test]
fn list_contains_list() {
    let long_list = [1, 2, 3, 4, 5, 5, 7, 4, 5, 6];
    let small_list = [4, 5, 6];
    let res = list_contains(&long_list, &small_list);
    println!("{:?}", res);
    assert!(res.0);
}
