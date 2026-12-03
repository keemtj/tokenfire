use quick_xml::escape::resolve_predefined_entity;
use quick_xml::events::{BytesStart, Event};
use quick_xml::{Reader, XmlVersion};
use std::collections::BTreeMap;

#[derive(Debug, PartialEq)]
enum Token {
    Start(String, BTreeMap<String, String>),
    End(String),
    Text(String),
}

fn start(tag: BytesStart<'_>) -> Token {
    let attributes = tag
        .attributes()
        .map(|attr| {
            let attr = attr.expect("valid XML attribute");
            (
                attr.key.as_ref().to_owned(),
                attr.normalized_value(XmlVersion::Implicit1_0)
                    .unwrap()
                    .into_owned(),
            )
        })
        .collect();
    Token::Start(tag.name().as_ref().to_owned(), attributes)
}

fn tokenize(xml: &str) -> Vec<Token> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().expand_empty_elements = true;
    let mut tokens = Vec::new();
    let mut text = String::new();
    loop {
        let event = reader.read_event().expect("valid XML");
        match event {
            Event::Text(value) => text.push_str(&value.xml10_content()),
            Event::CData(value) => text.push_str(&value.xml10_content()),
            Event::GeneralRef(value) => {
                if let Some(ch) = value.resolve_char_ref().unwrap() {
                    text.push(ch);
                } else {
                    let name = value.xml10_content();
                    text.push_str(resolve_predefined_entity(&name).expect("defined XML entity"));
                }
            }
            Event::Start(_) | Event::End(_) | Event::Eof => {
                if !text.is_empty() {
                    tokens.push(Token::Text(std::mem::take(&mut text)));
                }
                match event {
                    Event::Start(tag) => tokens.push(start(tag)),
                    Event::End(tag) => tokens.push(Token::End(tag.name().as_ref().to_owned())),
                    Event::Eof => return tokens,
                    _ => unreachable!(),
                }
            }
            Event::Decl(_) | Event::Comment(_) => {}
            unexpected => panic!("unexpected event {unexpected:?}"),
        }
    }
}

fn values_match(expected: &str, actual: &str) -> bool {
    expected == actual
        || matches!(
            (expected.parse::<f64>(), actual.parse::<f64>()),
            (Ok(a), Ok(b)) if (a - b).abs() <= 1e-6
        )
}

pub fn assert_normalized_eq(expected: &str, actual: &str, case: &str) {
    let expected = tokenize(expected);
    let actual = tokenize(actual);
    for (index, (expected, actual)) in expected.iter().zip(&actual).enumerate() {
        if let (Token::Start(name, attrs), Token::Start(other_name, other_attrs)) =
            (expected, actual)
        {
            assert_eq!(name, other_name, "{case}, element at token {index}");
            assert_eq!(
                attrs.keys().collect::<Vec<_>>(),
                other_attrs.keys().collect::<Vec<_>>(),
                "{case}, <{name}> at token {index}, attribute names"
            );
            for (key, value) in attrs {
                let other = &other_attrs[key];
                assert!(
                    values_match(value, other),
                    "{case}, <{name}> at token {index}, {key}: expected {:.160?}, got {:.160?}",
                    value,
                    other
                );
            }
        } else {
            assert_eq!(expected, actual, "{case}, token {index}");
        }
    }
    assert_eq!(expected.len(), actual.len(), "{case}, token count");
}
