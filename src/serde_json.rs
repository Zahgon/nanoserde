use ::core::str::Chars;
use ::core::{error::Error, fmt::Write, time::Duration};

use ::alloc::boxed::Box;
use ::alloc::collections::{BTreeMap, BTreeSet, LinkedList};
use ::alloc::format;
use ::alloc::string::{String, ToString};
use ::alloc::vec::Vec;

#[non_exhaustive]
pub struct SerJsonState {
    pub out: String,
}

impl SerJsonState {
    pub fn new(out: String) -> Self { panic!("STUB: not implemented") }

    pub fn indent(&mut self, _d: usize) { panic!("STUB: not implemented") }

    pub fn field(&mut self, d: usize, field: &str) { panic!("STUB: not implemented") }

    pub fn label(&mut self, label: &str) { panic!("STUB: not implemented") }

    pub fn conl(&mut self) { panic!("STUB: not implemented") }

    pub fn st_pre(&mut self) { panic!("STUB: not implemented") }

    pub fn st_post(&mut self, d: usize) { panic!("STUB: not implemented") }
}

pub trait SerJson {
    
    fn serialize_json(&self) -> String { panic!("STUB: not implemented") }

    fn ser_json(&self, d: usize, s: &mut SerJsonState);
}

pub trait DeJson: Sized {
    
    fn deserialize_json(input: &str) -> Result<Self, DeJsonErr> { panic!("STUB: not implemented") }

    fn de_json(state: &mut DeJsonState, input: &mut Chars) -> Result<Self, DeJsonErr>;
}

#[derive(PartialEq, Debug, Default, Clone)]
#[non_exhaustive]
pub enum DeJsonTok {
    Str,
    Char(char),
    U64(u64),
    I64(i64),
    F64(f64),
    Bool(bool),
    BareIdent,
    Null,
    Colon,
    CurlyOpen,
    CurlyClose,
    BlockOpen,
    BlockClose,
    Comma,
    #[default]
    Bof,
    Eof,
}

#[derive(Default)]
#[non_exhaustive]
pub struct DeJsonState {
    pub cur: char,
    pub tok: DeJsonTok,
    pub strbuf: String,
    pub numbuf: String,
    pub identbuf: String,
    pub line: usize,
    pub col: usize,
}

#[derive(Clone)]
#[non_exhaustive]
pub enum DeJsonErrReason {
    UnexpectedKey(String),
    UnexpectedToken(DeJsonTok, String),
    MissingKey(String),
    NoSuchEnum(String),
    OutOfRange(String),
    WrongType(String),
    CannotParse(String),
}

#[derive(Clone)]
pub struct DeJsonErr {
    pub line: usize,
    pub col: usize,
    pub msg: DeJsonErrReason,
}

impl core::fmt::Debug for DeJsonErrReason {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result { panic!("STUB: not implemented") }
}

impl core::fmt::Debug for DeJsonErr {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result { panic!("STUB: not implemented") }
}

impl core::fmt::Display for DeJsonErr {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result { panic!("STUB: not implemented") }
}

impl Error for DeJsonErr {}

impl DeJsonState {
    pub fn next(&mut self, i: &mut Chars) { panic!("STUB: not implemented") }

    pub fn err_exp(&self, name: &str) -> DeJsonErr { panic!("STUB: not implemented") }

    pub fn err_nf(&self, name: &str) -> DeJsonErr { panic!("STUB: not implemented") }

    pub fn err_enum(&self, name: &str) -> DeJsonErr { panic!("STUB: not implemented") }

    pub fn err_token(&self, what: &str) -> DeJsonErr { panic!("STUB: not implemented") }

    pub fn err_range(&self, what: &str) -> DeJsonErr { panic!("STUB: not implemented") }

    pub fn err_type(&self, what: &str) -> DeJsonErr { panic!("STUB: not implemented") }

    pub fn err_parse(&self, what: &str) -> DeJsonErr { panic!("STUB: not implemented") }

    pub fn eat_comma_block(&mut self, i: &mut Chars) -> Result<(), DeJsonErr> { panic!("STUB: not implemented") }

    pub fn whole_field(&mut self, i: &mut Chars) -> Result<(), DeJsonErr> { panic!("STUB: not implemented") }

    pub fn eat_comma_curly(&mut self, i: &mut Chars) -> Result<(), DeJsonErr> { panic!("STUB: not implemented") }

    pub fn colon(&mut self, i: &mut Chars) -> Result<(), DeJsonErr> { panic!("STUB: not implemented") }

    pub fn string(&mut self, i: &mut Chars) -> Result<(), DeJsonErr> { panic!("STUB: not implemented") }

    pub fn next_colon(&mut self, i: &mut Chars) -> Result<(), DeJsonErr> { panic!("STUB: not implemented") }

    pub fn next_str(&mut self) -> Option<()> { panic!("STUB: not implemented") }

    pub fn block_open(&mut self, i: &mut Chars) -> Result<(), DeJsonErr> { panic!("STUB: not implemented") }

    pub fn block_close(&mut self, i: &mut Chars) -> Result<(), DeJsonErr> { panic!("STUB: not implemented") }

    pub fn curly_open(&mut self, i: &mut Chars) -> Result<(), DeJsonErr> { panic!("STUB: not implemented") }

    pub fn curly_close(&mut self, i: &mut Chars) -> Result<(), DeJsonErr> { panic!("STUB: not implemented") }

    pub fn u64_range(&mut self, max: u64) -> Result<u64, DeJsonErr> { panic!("STUB: not implemented") }

    pub fn i64_range(&mut self, min: i64, max: i64) -> Result<i64, DeJsonErr> { panic!("STUB: not implemented") }

    pub fn as_f64(&mut self) -> Result<f64, DeJsonErr> { panic!("STUB: not implemented") }

    pub fn as_bool(&mut self) -> Result<bool, DeJsonErr> { panic!("STUB: not implemented") }

    pub fn as_string(&mut self) -> Result<String, DeJsonErr> { panic!("STUB: not implemented") }

    pub fn next_tok(&mut self, i: &mut Chars) -> Result<(), DeJsonErr> { panic!("STUB: not implemented") }

    fn hex_unescape_char(&mut self, i: &mut Chars) -> Option<char> { panic!("STUB: not implemented") }
}

macro_rules! impl_ser_de_json_unsigned {
    ( $ ty: ident, $ max: expr) => {
        impl SerJson for $ty {
            fn ser_json(&self, _d: usize, s: &mut SerJsonState) {
                _ = write!(s.out, "{self}");
            }
        }

        impl DeJson for $ty {
            fn de_json(s: &mut DeJsonState, i: &mut Chars) -> Result<$ty, DeJsonErr> {
                let val = s.u64_range($max as u64)?;
                s.next_tok(i)?;
                return Ok(val as $ty);
            }
        }
    };
}

macro_rules! impl_ser_de_json_signed {
    ( $ ty: ident, $ min: expr, $ max: expr) => {
        impl SerJson for $ty {
            fn ser_json(&self, _d: usize, s: &mut SerJsonState) {
                _ = write!(s.out, "{self}");
            }
        }

        impl DeJson for $ty {
            fn de_json(s: &mut DeJsonState, i: &mut Chars) -> Result<$ty, DeJsonErr> {
                
                let val = s.i64_range($min as i64, $max as i64)?;
                s.next_tok(i)?;
                return Ok(val as $ty);
            }
        }
    };
}

macro_rules! impl_ser_de_json_float {
    ( $ ty: ident) => {
        impl SerJson for $ty {
            fn ser_json(&self, _d: usize, s: &mut SerJsonState) {
                _ = write!(s.out, "{self:?}");
            }
        }

        impl DeJson for $ty {
            fn de_json(s: &mut DeJsonState, i: &mut Chars) -> Result<$ty, DeJsonErr> {
                
                let val = s.as_f64()?;
                s.next_tok(i)?;
                return Ok(val as $ty);
            }
        }
    };
}

impl_ser_de_json_unsigned!(usize, u64::MAX);
impl_ser_de_json_unsigned!(u64, u64::MAX);
impl_ser_de_json_unsigned!(u32, u32::MAX);
impl_ser_de_json_unsigned!(u16, u16::MAX);
impl_ser_de_json_unsigned!(u8, u8::MAX);
impl_ser_de_json_signed!(i64, i64::MIN, i64::MAX);
impl_ser_de_json_signed!(i32, i32::MIN, i32::MAX);
impl_ser_de_json_signed!(i16, i16::MIN, i16::MAX);
impl_ser_de_json_signed!(i8, i8::MIN, i8::MAX);
impl_ser_de_json_float!(f64);
impl_ser_de_json_float!(f32);

impl<T> SerJson for Option<T>
where
    T: SerJson,
{
    fn ser_json(&self, d: usize, s: &mut SerJsonState) { panic!("STUB: not implemented") }
}

impl<T> DeJson for Option<T>
where
    T: DeJson,
{
    fn de_json(s: &mut DeJsonState, i: &mut Chars) -> Result<Self, DeJsonErr> { panic!("STUB: not implemented") }
}

impl SerJson for () {
    fn ser_json(&self, _d: usize, s: &mut SerJsonState) { panic!("STUB: not implemented") }
}

impl DeJson for () {
    fn de_json(s: &mut DeJsonState, i: &mut Chars) -> Result<(), DeJsonErr> { panic!("STUB: not implemented") }
}

impl SerJson for bool {
    fn ser_json(&self, _d: usize, s: &mut SerJsonState) { panic!("STUB: not implemented") }
}

impl DeJson for bool {
    fn de_json(s: &mut DeJsonState, i: &mut Chars) -> Result<bool, DeJsonErr> { panic!("STUB: not implemented") }
}

macro_rules! impl_ser_json_string {
    ($ty: ident) => {
        impl SerJson for $ty {
            fn ser_json(&self, _d: usize, s: &mut SerJsonState) {
                s.out.push('"');
                for c in self.chars() {
                    match c {
                        '\x08' => s.out += "\\b",
                        '\x0C' => s.out += "\\f",
                        '\n' => s.out += "\\n",
                        '\r' => s.out += "\\r",
                        '\t' => s.out += "\\t",
                        _ if c.is_ascii_control() => {
                            let _ = write!(s.out, "\\u{:04x}", c as u32);
                        }
                        '\\' => s.out += "\\\\",
                        '"' => s.out += "\\\"",
                        _ => s.out.push(c),
                    }
                }
                s.out.push('"');
            }
        }
    };
}

impl_ser_json_string!(String);
impl_ser_json_string!(str);

impl DeJson for String {
    fn de_json(s: &mut DeJsonState, i: &mut Chars) -> Result<String, DeJsonErr> { panic!("STUB: not implemented") }
}

impl<T> SerJson for Vec<T>
where
    T: SerJson,
{
    fn ser_json(&self, d: usize, s: &mut SerJsonState) { panic!("STUB: not implemented") }
}

impl<T> DeJson for Vec<T>
where
    T: DeJson,
{
    fn de_json(s: &mut DeJsonState, i: &mut Chars) -> Result<Vec<T>, DeJsonErr> { panic!("STUB: not implemented") }
}

#[cfg(feature = "std")]
impl<T> SerJson for std::collections::HashSet<T>
where
    T: SerJson,
{
    fn ser_json(&self, d: usize, s: &mut SerJsonState) { panic!("STUB: not implemented") }
}

#[cfg(feature = "std")]
impl<T> DeJson for std::collections::HashSet<T>
where
    T: DeJson + core::hash::Hash + Eq,
{
    fn de_json(s: &mut DeJsonState, i: &mut Chars) -> Result<Self, DeJsonErr> { panic!("STUB: not implemented") }
}

impl<T> SerJson for LinkedList<T>
where
    T: SerJson,
{
    fn ser_json(&self, d: usize, s: &mut SerJsonState) { panic!("STUB: not implemented") }
}

impl<T> DeJson for LinkedList<T>
where
    T: DeJson,
{
    fn de_json(s: &mut DeJsonState, i: &mut Chars) -> Result<LinkedList<T>, DeJsonErr> { panic!("STUB: not implemented") }
}

impl<T> SerJson for BTreeSet<T>
where
    T: SerJson,
{
    fn ser_json(&self, d: usize, s: &mut SerJsonState) { panic!("STUB: not implemented") }
}

impl<T> DeJson for BTreeSet<T>
where
    T: DeJson + Ord,
{
    fn de_json(s: &mut DeJsonState, i: &mut Chars) -> Result<BTreeSet<T>, DeJsonErr> { panic!("STUB: not implemented") }
}

impl<T> SerJson for [T]
where
    T: SerJson,
{
    fn ser_json(&self, d: usize, s: &mut SerJsonState) { panic!("STUB: not implemented") }
}

impl<T, const N: usize> SerJson for [T; N]
where
    T: SerJson,
{
    #[inline(always)]
    fn ser_json(&self, d: usize, s: &mut SerJsonState) { panic!("STUB: not implemented") }
}

impl<T, const N: usize> DeJson for [T; N]
where
    T: DeJson,
{
    fn de_json(o: &mut DeJsonState, d: &mut Chars) -> Result<Self, DeJsonErr> { panic!("STUB: not implemented") }
}

fn de_json_comma_block<T>(s: &mut DeJsonState, i: &mut Chars) -> Result<T, DeJsonErr>
where
    T: DeJson,
{ panic!("STUB: not implemented") }

impl<A, B> SerJson for (A, B)
where
    A: SerJson,
    B: SerJson,
{
    fn ser_json(&self, d: usize, s: &mut SerJsonState) { panic!("STUB: not implemented") }
}

impl<A, B> DeJson for (A, B)
where
    A: DeJson,
    B: DeJson,
{
    fn de_json(s: &mut DeJsonState, i: &mut Chars) -> Result<(A, B), DeJsonErr> { panic!("STUB: not implemented") }
}

impl<A, B, C> SerJson for (A, B, C)
where
    A: SerJson,
    B: SerJson,
    C: SerJson,
{
    fn ser_json(&self, d: usize, s: &mut SerJsonState) { panic!("STUB: not implemented") }
}

impl<A, B, C> DeJson for (A, B, C)
where
    A: DeJson,
    B: DeJson,
    C: DeJson,
{
    fn de_json(s: &mut DeJsonState, i: &mut Chars) -> Result<(A, B, C), DeJsonErr> { panic!("STUB: not implemented") }
}

impl<A, B, C, D> SerJson for (A, B, C, D)
where
    A: SerJson,
    B: SerJson,
    C: SerJson,
    D: SerJson,
{
    fn ser_json(&self, d: usize, s: &mut SerJsonState) { panic!("STUB: not implemented") }
}

impl<A, B, C, D> DeJson for (A, B, C, D)
where
    A: DeJson,
    B: DeJson,
    C: DeJson,
    D: DeJson,
{
    fn de_json(s: &mut DeJsonState, i: &mut Chars) -> Result<(A, B, C, D), DeJsonErr> { panic!("STUB: not implemented") }
}

#[cfg(feature = "std")]
impl<K, V, S> SerJson for std::collections::HashMap<K, V, S>
where
    K: SerJson,
    V: SerJson,
{
    fn ser_json(&self, d: usize, s: &mut SerJsonState) { panic!("STUB: not implemented") }
}

#[cfg(feature = "std")]
impl<K, V, S> DeJson for std::collections::HashMap<K, V, S>
where
    K: DeJson + Eq + core::hash::Hash,
    V: DeJson,
    S: core::hash::BuildHasher + Default,
{
    fn de_json(s: &mut DeJsonState, i: &mut Chars) -> Result<Self, DeJsonErr> { panic!("STUB: not implemented") }
}

impl<K, V> SerJson for BTreeMap<K, V>
where
    K: SerJson,
    V: SerJson,
{
    fn ser_json(&self, d: usize, s: &mut SerJsonState) { panic!("STUB: not implemented") }
}

impl<K, V> DeJson for BTreeMap<K, V>
where
    K: DeJson + Eq + Ord,
    V: DeJson,
{
    fn de_json(s: &mut DeJsonState, i: &mut Chars) -> Result<Self, DeJsonErr> { panic!("STUB: not implemented") }
}

impl<T> SerJson for Box<T>
where
    T: SerJson,
{
    fn ser_json(&self, d: usize, s: &mut SerJsonState) { panic!("STUB: not implemented") }
}

impl<T> DeJson for Box<T>
where
    T: DeJson,
{
    fn de_json(s: &mut DeJsonState, i: &mut Chars) -> Result<Box<T>, DeJsonErr> { panic!("STUB: not implemented") }
}

impl SerJson for Duration {
    fn ser_json(&self, _d: usize, s: &mut SerJsonState) { panic!("STUB: not implemented") }
}

impl DeJson for Duration {
    fn de_json(s: &mut DeJsonState, i: &mut Chars) -> Result<Duration, DeJsonErr> { panic!("STUB: not implemented") }
}

#[cfg(feature = "std")]
impl SerJson for std::time::SystemTime {
    fn ser_json(&self, d: usize, s: &mut SerJsonState) { panic!("STUB: not implemented") }
}

#[cfg(feature = "std")]
impl DeJson for std::time::SystemTime {
    fn de_json(s: &mut DeJsonState, i: &mut Chars) -> Result<std::time::SystemTime, DeJsonErr> { panic!("STUB: not implemented") }
}
