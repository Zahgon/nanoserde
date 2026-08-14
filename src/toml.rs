use ::core::error::Error;
use ::core::str::Chars;

use ::alloc::format;
use ::alloc::string::{String, ToString};
use ::alloc::{collections::BTreeMap, vec, vec::Vec};

macro_rules! ident_chars {
    () => {
        '\u{41}'..='\u{5A}'
        | '\u{61}'..='\u{7A}'
        | '\u{30}'..='\u{39}'
        | '\u{5F}'
        | '\u{B2}'
        | '\u{B3}'
        | '\u{B9}'
        | '\u{BC}'..='\u{BE}'
        | '\u{C0}'..='\u{D6}'
        | '\u{D8}'..='\u{F6}'
        | '\u{F8}'..='\u{37D}'
        | '\u{37F}'..='\u{1FFF}'
        | '\u{200C}'..='\u{200D}'
        | '\u{203F}'..='\u{2040}'
        | '\u{2070}'..='\u{218F}'
        | '\u{2460}'..='\u{24FF}'
        | '\u{2C00}'..='\u{2FEF}'
        | '\u{3001}'..='\u{D7FF}'
        | '\u{F900}'..='\u{FDCF}'
        | '\u{FDF0}'..='\u{FFFD}'
        | '\u{10000}'..='\u{EFFFF}'
    }
}

macro_rules! ident_term_chars {
    () => {
        ' ' | '\t' | '\r' | '\n' | '\0' | '=' | ']'
    };
}

#[derive(Default)]
#[non_exhaustive]
pub struct TomlParser {
    cur: char,
    line: usize,
    col: usize,
}

#[derive(PartialEq, Debug)]
#[non_exhaustive]
pub enum TomlTok {
    Ident(String),
    Str(String),
    U64(u64),
    I64(i64),
    F64(f64),
    Bool(bool),
    
    Nan(bool),
    Inf(bool),
    Date(String),
    Equals,
    BlockOpen,
    BlockClose,
    Comma,
    Eof,
}

impl From<TomlTok> for String {
    fn from(value: TomlTok) -> Self { panic!("STUB: not implemented") }
}

#[derive(Debug, PartialEq)]
pub enum Toml {
    Str(String),
    Bool(bool),
    Num(f64),
    Date(String),
    Array(Vec<BTreeMap<String, Toml>>),
    SimpleArray(Vec<Toml>),
}

impl core::ops::Index<usize> for Toml {
    type Output = BTreeMap<String, Toml>;

    fn index(&self, index: usize) -> &Self::Output { panic!("STUB: not implemented") }
}

impl Toml {
    
    pub fn num(&self) -> f64 { panic!("STUB: not implemented") }
    
    pub fn str(&self) -> &str { panic!("STUB: not implemented") }
    
    pub fn boolean(&self) -> bool { panic!("STUB: not implemented") }
    
    pub fn date(&self) -> String { panic!("STUB: not implemented") }
    
    pub fn arr(&self) -> &Vec<BTreeMap<String, Toml>> { panic!("STUB: not implemented") }
    
    pub fn simple_arr(&self) -> &Vec<Toml> { panic!("STUB: not implemented") }
}

#[derive(Clone)]
#[non_exhaustive]
pub struct TomlErr {
    pub msg: String,
    pub line: usize,
    pub col: usize,
}

impl core::fmt::Debug for TomlErr {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result { panic!("STUB: not implemented") }
}

impl core::fmt::Display for TomlErr {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result { panic!("STUB: not implemented") }
}

struct Out {
    out: BTreeMap<String, Toml>,
    active_array_element: Option<(String, usize)>,
}
impl Out {
    fn start_array(&mut self, key: &str) { panic!("STUB: not implemented") }

    fn out(&mut self) -> &mut BTreeMap<String, Toml> { panic!("STUB: not implemented") }
}

impl Error for TomlErr {}

impl TomlParser {
    
    pub fn parse(data: &str) -> Result<BTreeMap<String, Toml>, TomlErr> { panic!("STUB: not implemented") }

    fn parse_line(
        &mut self,
        i: &mut Chars,
        local_scope: &mut String,
        out: &mut Out,
    ) -> Result<bool, TomlErr> { panic!("STUB: not implemented") }

    #[allow(clippy::wrong_self_convention)]
    fn to_val(&mut self, tok: TomlTok, i: &mut Chars) -> Result<Toml, TomlErr> { panic!("STUB: not implemented") }

    fn parse_key_value(
        &mut self,
        local_scope: &String,
        key: String,
        i: &mut Chars,
        out: &mut BTreeMap<String, Toml>,
    ) -> Result<(), TomlErr> { panic!("STUB: not implemented") }

    fn next(&mut self, i: &mut Chars) { panic!("STUB: not implemented") }

    fn err_token(&self, tok: TomlTok) -> TomlErr { panic!("STUB: not implemented") }

    fn err_parse(&self, what: &str) -> TomlErr { panic!("STUB: not implemented") }

    fn next_tok(&mut self, i: &mut Chars) -> Result<TomlTok, TomlErr> { panic!("STUB: not implemented") }

    fn parse_ident(&mut self, i: &mut Chars, mut start: String) -> Result<TomlTok, TomlErr> { panic!("STUB: not implemented") }

    fn parse_num(&mut self, i: &mut Chars) -> Result<TomlTok, TomlErr> { panic!("STUB: not implemented") }
}
