use ::core::str::Chars;
use ::core::{error::Error, fmt::Write, time::Duration};

use ::alloc::boxed::Box;
use ::alloc::collections::{BTreeMap, BTreeSet, LinkedList};
use ::alloc::format;
use ::alloc::string::{String, ToString};
use ::alloc::vec::Vec;

pub struct SerRonState {
    pub out: String,
}

impl SerRonState {
    pub fn indent(&mut self, _d: usize) { panic!("STUB: not implemented") }

    pub fn field(&mut self, d: usize, field: &str) { panic!("STUB: not implemented") }

    pub fn conl(&mut self) { panic!("STUB: not implemented") }

    pub fn st_pre(&mut self) { panic!("STUB: not implemented") }

    pub fn st_post(&mut self, d: usize) { panic!("STUB: not implemented") }
}

pub trait SerRon {
    
    fn serialize_ron(&self) -> String { panic!("STUB: not implemented") }

    fn ser_ron(&self, indent_level: usize, state: &mut SerRonState);
}

pub trait DeRon: Sized {
    
    fn deserialize_ron(input: &str) -> Result<Self, DeRonErr> { panic!("STUB: not implemented") }

    fn de_ron(state: &mut DeRonState, input: &mut Chars) -> Result<Self, DeRonErr>;
}

#[derive(PartialEq, Debug, Default, Clone)]
pub enum DeRonTok {
    Ident,
    Str,
    U64(u64),
    I64(i64),
    F64(f64),
    Bool(bool),
    Char(char),
    Colon,
    CurlyOpen,
    CurlyClose,
    ParenOpen,
    ParenClose,
    BlockOpen,
    BlockClose,
    Comma,
    #[default]
    Bof,
    Eof,
}

#[derive(Default)]
#[non_exhaustive]
pub struct DeRonState {
    pub cur: char,
    pub tok: DeRonTok,
    pub strbuf: String,
    pub numbuf: String,
    pub identbuf: String,
    pub line: usize,
    pub col: usize,
}

#[derive(Clone)]
#[non_exhaustive]
pub enum DeRonErrReason {
    UnexpectedKey(String),
    UnexpectedToken(DeRonTok, String),
    MissingKey(String),
    NoSuchEnum(String),
    OutOfRange(String),
    WrongType(String),
    CannotParse(String),
}

#[derive(Clone)]
pub struct DeRonErr {
    pub line: usize,
    pub col: usize,
    pub msg: DeRonErrReason,
}

impl core::fmt::Debug for DeRonErrReason {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result { panic!("STUB: not implemented") }
}

impl core::fmt::Debug for DeRonErr {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result { panic!("STUB: not implemented") }
}

impl core::fmt::Display for DeRonErr {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result { panic!("STUB: not implemented") }
}

impl Error for DeRonErr {}

impl DeRonState {
    pub fn next(&mut self, i: &mut Chars) { panic!("STUB: not implemented") }

    pub fn err_exp(&self, name: &str) -> DeRonErr { panic!("STUB: not implemented") }

    pub fn err_nf(&self, name: &str) -> DeRonErr { panic!("STUB: not implemented") }

    pub fn err_enum(&self, name: &str) -> DeRonErr { panic!("STUB: not implemented") }

    pub fn err_token(&self, what: &str) -> DeRonErr { panic!("STUB: not implemented") }

    pub fn err_range(&self, what: &str) -> DeRonErr { panic!("STUB: not implemented") }

    pub fn err_type(&self, what: &str) -> DeRonErr { panic!("STUB: not implemented") }

    pub fn err_parse(&self, what: &str) -> DeRonErr { panic!("STUB: not implemented") }

    pub fn eat_comma_paren(&mut self, i: &mut Chars) -> Result<(), DeRonErr> { panic!("STUB: not implemented") }

    pub fn eat_comma_block(&mut self, i: &mut Chars) -> Result<(), DeRonErr> { panic!("STUB: not implemented") }

    pub fn eat_comma_curly(&mut self, i: &mut Chars) -> Result<(), DeRonErr> { panic!("STUB: not implemented") }

    pub fn colon(&mut self, i: &mut Chars) -> Result<(), DeRonErr> { panic!("STUB: not implemented") }

    pub fn ident(&mut self, i: &mut Chars) -> Result<(), DeRonErr> { panic!("STUB: not implemented") }

    pub fn next_colon(&mut self, i: &mut Chars) -> Result<(), DeRonErr> { panic!("STUB: not implemented") }

    pub fn next_ident(&mut self) -> Option<()> { panic!("STUB: not implemented") }

    pub fn paren_open(&mut self, i: &mut Chars) -> Result<(), DeRonErr> { panic!("STUB: not implemented") }

    pub fn paren_close(&mut self, i: &mut Chars) -> Result<(), DeRonErr> { panic!("STUB: not implemented") }

    pub fn block_open(&mut self, i: &mut Chars) -> Result<(), DeRonErr> { panic!("STUB: not implemented") }

    pub fn block_close(&mut self, i: &mut Chars) -> Result<(), DeRonErr> { panic!("STUB: not implemented") }

    pub fn curly_open(&mut self, i: &mut Chars) -> Result<(), DeRonErr> { panic!("STUB: not implemented") }

    pub fn curly_close(&mut self, i: &mut Chars) -> Result<(), DeRonErr> { panic!("STUB: not implemented") }

    pub fn u64_range(&mut self, max: u64) -> Result<u64, DeRonErr> { panic!("STUB: not implemented") }

    pub fn i64_range(&mut self, min: i64, max: i64) -> Result<i64, DeRonErr> { panic!("STUB: not implemented") }

    pub fn as_f64(&mut self) -> Result<f64, DeRonErr> { panic!("STUB: not implemented") }

    pub fn as_bool(&mut self) -> Result<bool, DeRonErr> { panic!("STUB: not implemented") }

    pub fn as_string(&mut self) -> Result<String, DeRonErr> { panic!("STUB: not implemented") }

    pub fn next_tok(&mut self, i: &mut Chars) -> Result<(), DeRonErr> { panic!("STUB: not implemented") }

    fn hex_unescape_char(&mut self, i: &mut Chars) -> Option<char> { panic!("STUB: not implemented") }
}

macro_rules! impl_ser_de_ron_unsigned {
    ( $ ty: ident, $ max: expr) => {
        impl SerRon for $ty {
            fn ser_ron(&self, _d: usize, s: &mut SerRonState) {
                _ = write!(s.out, "{self}");
            }
        }

        impl DeRon for $ty {
            fn de_ron(s: &mut DeRonState, i: &mut Chars) -> Result<$ty, DeRonErr> {
                
                let val = s.u64_range($max as u64)?;
                s.next_tok(i)?;
                return Ok(val as $ty);
            }
        }
    };
}

macro_rules! impl_ser_de_ron_signed {
    ( $ ty: ident, $ min: expr, $ max: expr) => {
        impl SerRon for $ty {
            fn ser_ron(&self, _d: usize, s: &mut SerRonState) {
                _ = write!(s.out, "{self}");
            }
        }

        impl DeRon for $ty {
            fn de_ron(s: &mut DeRonState, i: &mut Chars) -> Result<$ty, DeRonErr> {
                
                let val = s.i64_range($min as i64, $max as i64)?;
                s.next_tok(i)?;
                return Ok(val as $ty);
            }
        }
    };
}

macro_rules! impl_ser_de_ron_float {
    ( $ ty: ident) => {
        impl SerRon for $ty {
            fn ser_ron(&self, _d: usize, s: &mut SerRonState) {
                _ = write!(s.out, "{self:?}");
            }
        }

        impl DeRon for $ty {
            fn de_ron(s: &mut DeRonState, i: &mut Chars) -> Result<$ty, DeRonErr> {
                
                let val = s.as_f64()?;
                s.next_tok(i)?;
                return Ok(val as $ty);
            }
        }
    };
}

impl_ser_de_ron_unsigned!(usize, u64::MAX);
impl_ser_de_ron_unsigned!(u64, u64::MAX);
impl_ser_de_ron_unsigned!(u32, u32::MAX);
impl_ser_de_ron_unsigned!(u16, u16::MAX);
impl_ser_de_ron_unsigned!(u8, u8::MAX);
impl_ser_de_ron_signed!(i64, i64::MIN, i64::MAX);
impl_ser_de_ron_signed!(i32, i32::MIN, i32::MAX);
impl_ser_de_ron_signed!(i16, i16::MIN, i16::MAX);
impl_ser_de_ron_signed!(i8, i8::MIN, i8::MAX);
impl_ser_de_ron_float!(f64);
impl_ser_de_ron_float!(f32);

impl<T> SerRon for Option<T>
where
    T: SerRon,
{
    fn ser_ron(&self, d: usize, s: &mut SerRonState) { panic!("STUB: not implemented") }
}

impl<T> DeRon for Option<T>
where
    T: DeRon,
{
    fn de_ron(s: &mut DeRonState, i: &mut Chars) -> Result<Self, DeRonErr> { panic!("STUB: not implemented") }
}

impl SerRon for bool {
    fn ser_ron(&self, _d: usize, s: &mut SerRonState) { panic!("STUB: not implemented") }
}

impl DeRon for bool {
    fn de_ron(s: &mut DeRonState, i: &mut Chars) -> Result<bool, DeRonErr> { panic!("STUB: not implemented") }
}

impl SerRon for String {
    fn ser_ron(&self, _d: usize, s: &mut SerRonState) { panic!("STUB: not implemented") }
}

impl DeRon for String {
    fn de_ron(s: &mut DeRonState, i: &mut Chars) -> Result<String, DeRonErr> { panic!("STUB: not implemented") }
}

impl<T> SerRon for Vec<T>
where
    T: SerRon,
{
    fn ser_ron(&self, d: usize, s: &mut SerRonState) { panic!("STUB: not implemented") }
}

impl<T> DeRon for Vec<T>
where
    T: DeRon,
{
    fn de_ron(s: &mut DeRonState, i: &mut Chars) -> Result<Vec<T>, DeRonErr> { panic!("STUB: not implemented") }
}

#[cfg(feature = "std")]
impl<T> SerRon for std::collections::HashSet<T>
where
    T: SerRon,
{
    fn ser_ron(&self, d: usize, s: &mut SerRonState) { panic!("STUB: not implemented") }
}

#[cfg(feature = "std")]
impl<T> DeRon for std::collections::HashSet<T>
where
    T: DeRon + core::hash::Hash + Eq,
{
    fn de_ron(s: &mut DeRonState, i: &mut Chars) -> Result<Self, DeRonErr> { panic!("STUB: not implemented") }
}

impl<T> SerRon for LinkedList<T>
where
    T: SerRon,
{
    fn ser_ron(&self, d: usize, s: &mut SerRonState) { panic!("STUB: not implemented") }
}

impl<T> DeRon for LinkedList<T>
where
    T: DeRon,
{
    fn de_ron(s: &mut DeRonState, i: &mut Chars) -> Result<LinkedList<T>, DeRonErr> { panic!("STUB: not implemented") }
}

impl<T> SerRon for BTreeSet<T>
where
    T: SerRon,
{
    fn ser_ron(&self, d: usize, s: &mut SerRonState) { panic!("STUB: not implemented") }
}

impl<T> DeRon for BTreeSet<T>
where
    T: DeRon + Ord,
{
    fn de_ron(s: &mut DeRonState, i: &mut Chars) -> Result<BTreeSet<T>, DeRonErr> { panic!("STUB: not implemented") }
}

impl<T> SerRon for [T]
where
    T: SerRon,
{
    fn ser_ron(&self, d: usize, s: &mut SerRonState) { panic!("STUB: not implemented") }
}

impl<T, const N: usize> SerRon for [T; N]
where
    T: SerRon,
{
    #[inline(always)]
    fn ser_ron(&self, d: usize, s: &mut SerRonState) { panic!("STUB: not implemented") }
}

impl<T, const N: usize> DeRon for [T; N]
where
    T: DeRon,
{
    fn de_ron(o: &mut DeRonState, d: &mut Chars) -> Result<Self, DeRonErr> { panic!("STUB: not implemented") }
}

fn de_ron_comma_paren<T>(s: &mut DeRonState, i: &mut Chars) -> Result<T, DeRonErr>
where
    T: DeRon,
{ panic!("STUB: not implemented") }

impl SerRon for () {
    fn ser_ron(&self, _d: usize, s: &mut SerRonState) { panic!("STUB: not implemented") }
}

impl DeRon for () {
    fn de_ron(s: &mut DeRonState, i: &mut Chars) -> Result<(), DeRonErr> { panic!("STUB: not implemented") }
}

impl<A, B> SerRon for (A, B)
where
    A: SerRon,
    B: SerRon,
{
    fn ser_ron(&self, d: usize, s: &mut SerRonState) { panic!("STUB: not implemented") }
}

impl<A, B> DeRon for (A, B)
where
    A: DeRon,
    B: DeRon,
{
    fn de_ron(s: &mut DeRonState, i: &mut Chars) -> Result<(A, B), DeRonErr> { panic!("STUB: not implemented") }
}

impl<A, B, C> SerRon for (A, B, C)
where
    A: SerRon,
    B: SerRon,
    C: SerRon,
{
    fn ser_ron(&self, d: usize, s: &mut SerRonState) { panic!("STUB: not implemented") }
}

impl<A, B, C> DeRon for (A, B, C)
where
    A: DeRon,
    B: DeRon,
    C: DeRon,
{
    fn de_ron(s: &mut DeRonState, i: &mut Chars) -> Result<(A, B, C), DeRonErr> { panic!("STUB: not implemented") }
}

impl<A, B, C, D> SerRon for (A, B, C, D)
where
    A: SerRon,
    B: SerRon,
    C: SerRon,
    D: SerRon,
{
    fn ser_ron(&self, d: usize, s: &mut SerRonState) { panic!("STUB: not implemented") }
}

impl<A, B, C, D> DeRon for (A, B, C, D)
where
    A: DeRon,
    B: DeRon,
    C: DeRon,
    D: DeRon,
{
    fn de_ron(s: &mut DeRonState, i: &mut Chars) -> Result<(A, B, C, D), DeRonErr> { panic!("STUB: not implemented") }
}

#[cfg(feature = "std")]
impl<K, V> SerRon for std::collections::HashMap<K, V>
where
    K: SerRon,
    V: SerRon,
{
    fn ser_ron(&self, d: usize, s: &mut SerRonState) { panic!("STUB: not implemented") }
}

#[cfg(feature = "std")]
impl<K, V> DeRon for std::collections::HashMap<K, V>
where
    K: DeRon + Eq + core::hash::Hash,
    V: DeRon,
{
    fn de_ron(s: &mut DeRonState, i: &mut Chars) -> Result<Self, DeRonErr> { panic!("STUB: not implemented") }
}

impl<K, V> SerRon for BTreeMap<K, V>
where
    K: SerRon,
    V: SerRon,
{
    fn ser_ron(&self, d: usize, s: &mut SerRonState) { panic!("STUB: not implemented") }
}

impl<K, V> DeRon for BTreeMap<K, V>
where
    K: DeRon + Eq + Ord,
    V: DeRon,
{
    fn de_ron(s: &mut DeRonState, i: &mut Chars) -> Result<Self, DeRonErr> { panic!("STUB: not implemented") }
}

impl<T> SerRon for Box<T>
where
    T: SerRon,
{
    fn ser_ron(&self, d: usize, s: &mut SerRonState) { panic!("STUB: not implemented") }
}

impl<T> DeRon for Box<T>
where
    T: DeRon,
{
    fn de_ron(s: &mut DeRonState, i: &mut Chars) -> Result<Box<T>, DeRonErr> { panic!("STUB: not implemented") }
}

impl SerRon for Duration {
    fn ser_ron(&self, _d: usize, s: &mut SerRonState) { panic!("STUB: not implemented") }
}

impl DeRon for Duration {
    fn de_ron(s: &mut DeRonState, i: &mut Chars) -> Result<Duration, DeRonErr> { panic!("STUB: not implemented") }
}

#[cfg(feature = "std")]
impl SerRon for std::time::SystemTime {
    fn ser_ron(&self, d: usize, s: &mut SerRonState) { panic!("STUB: not implemented") }
}

#[cfg(feature = "std")]
impl DeRon for std::time::SystemTime {
    fn de_ron(s: &mut DeRonState, i: &mut Chars) -> Result<std::time::SystemTime, DeRonErr> { panic!("STUB: not implemented") }
}
