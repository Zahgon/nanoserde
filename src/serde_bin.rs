use ::core::error::Error;
use ::core::{convert::TryInto, time::Duration};

use ::alloc::borrow::ToOwned;
use ::alloc::boxed::Box;
use ::alloc::collections::{BTreeMap, BTreeSet, LinkedList};
use ::alloc::string::String;
use ::alloc::vec::Vec;

pub trait SerBin {
    
    fn serialize_bin(&self) -> Vec<u8> { panic!("STUB: not implemented") }

    fn ser_bin(&self, output: &mut Vec<u8>);
}

pub trait DeBin: Sized {
    
    fn deserialize_bin(d: &[u8]) -> Result<Self, DeBinErr> { panic!("STUB: not implemented") }

    fn de_bin(offset: &mut usize, bytes: &[u8]) -> Result<Self, DeBinErr>;
}

#[derive(Clone)]
#[non_exhaustive]
pub enum DeBinErrReason {
    Length {
        
        expected_length: usize,
        
        actual_length: usize,
    },
    Range(String),
    UnknownDiscriminant(isize),
}

#[derive(Clone)]
pub struct DeBinErr {
    
    pub o: usize,
    pub msg: DeBinErrReason,
}

impl DeBinErr {
    
    pub fn new(offset: usize, expected_length: usize, actual_length: usize) -> Self { panic!("STUB: not implemented") }
}

impl core::fmt::Debug for DeBinErr {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result { panic!("STUB: not implemented") }
}

impl core::fmt::Display for DeBinErr {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result { panic!("STUB: not implemented") }
}

impl Error for DeBinErr {}

macro_rules! impl_ser_de_bin_for {
    ($ty:ident) => {
        impl SerBin for $ty {
            fn ser_bin(&self, s: &mut Vec<u8>) {
                let du8 = self.to_le_bytes();
                s.extend_from_slice(&du8);
            }
        }

        impl DeBin for $ty {
            fn de_bin(o: &mut usize, d: &[u8]) -> Result<$ty, DeBinErr> {
                let expected_length = core::mem::size_of::<$ty>();
                if *o + expected_length > d.len() {
                    return Err(DeBinErr {
                        o: *o,
                        msg: DeBinErrReason::Length {
                            expected_length,
                            actual_length: d.len(),
                        },
                    });
                }

                let ret: $ty =
                    <$ty>::from_le_bytes(d[*o..(*o + expected_length)].try_into().unwrap());
                *o += expected_length;
                Ok(ret)
            }
        }
    };
}

impl_ser_de_bin_for!(f64);
impl_ser_de_bin_for!(f32);
impl_ser_de_bin_for!(u128);
impl_ser_de_bin_for!(i128);
impl_ser_de_bin_for!(u64);
impl_ser_de_bin_for!(i64);
impl_ser_de_bin_for!(u32);
impl_ser_de_bin_for!(i32);
impl_ser_de_bin_for!(u16);
impl_ser_de_bin_for!(i16);
impl_ser_de_bin_for!(i8);

impl SerBin for usize {
    fn ser_bin(&self, s: &mut Vec<u8>) { panic!("STUB: not implemented") }
}

impl DeBin for usize {
    fn de_bin(o: &mut usize, d: &[u8]) -> Result<usize, DeBinErr> { panic!("STUB: not implemented") }
}

impl DeBin for u8 {
    fn de_bin(o: &mut usize, d: &[u8]) -> Result<u8, DeBinErr> { panic!("STUB: not implemented") }
}

impl SerBin for u8 {
    fn ser_bin(&self, s: &mut Vec<u8>) { panic!("STUB: not implemented") }
}

impl SerBin for bool {
    fn ser_bin(&self, s: &mut Vec<u8>) { panic!("STUB: not implemented") }
}

impl DeBin for bool {
    fn de_bin(o: &mut usize, d: &[u8]) -> Result<bool, DeBinErr> { panic!("STUB: not implemented") }
}

impl SerBin for String {
    fn ser_bin(&self, s: &mut Vec<u8>) { panic!("STUB: not implemented") }
}

impl DeBin for String {
    fn de_bin(o: &mut usize, d: &[u8]) -> Result<String, DeBinErr> { panic!("STUB: not implemented") }
}

impl<T> SerBin for Vec<T>
where
    T: SerBin,
{
    fn ser_bin(&self, s: &mut Vec<u8>) { panic!("STUB: not implemented") }
}

impl<T> DeBin for Vec<T>
where
    T: DeBin,
{
    fn de_bin(o: &mut usize, d: &[u8]) -> Result<Vec<T>, DeBinErr> { panic!("STUB: not implemented") }
}

impl<T> SerBin for LinkedList<T>
where
    T: SerBin,
{
    fn ser_bin(&self, s: &mut Vec<u8>) { panic!("STUB: not implemented") }
}

impl<T> DeBin for LinkedList<T>
where
    T: DeBin,
{
    fn de_bin(o: &mut usize, d: &[u8]) -> Result<LinkedList<T>, DeBinErr> { panic!("STUB: not implemented") }
}

#[cfg(feature = "std")]
impl<T> SerBin for std::collections::HashSet<T>
where
    T: SerBin,
{
    fn ser_bin(&self, s: &mut Vec<u8>) { panic!("STUB: not implemented") }
}

#[cfg(feature = "std")]
impl<T> DeBin for std::collections::HashSet<T>
where
    T: DeBin + core::hash::Hash + Eq,
{
    fn de_bin(o: &mut usize, d: &[u8]) -> Result<Self, DeBinErr> { panic!("STUB: not implemented") }
}

impl<T> SerBin for BTreeSet<T>
where
    T: SerBin,
{
    fn ser_bin(&self, s: &mut Vec<u8>) { panic!("STUB: not implemented") }
}

impl<T> DeBin for BTreeSet<T>
where
    T: DeBin + Ord,
{
    fn de_bin(o: &mut usize, d: &[u8]) -> Result<BTreeSet<T>, DeBinErr> { panic!("STUB: not implemented") }
}

impl<T> SerBin for Option<T>
where
    T: SerBin,
{
    fn ser_bin(&self, s: &mut Vec<u8>) { panic!("STUB: not implemented") }
}

impl<T> DeBin for Option<T>
where
    T: DeBin,
{
    fn de_bin(o: &mut usize, d: &[u8]) -> Result<Option<T>, DeBinErr> { panic!("STUB: not implemented") }
}

impl<T> SerBin for [T]
where
    T: SerBin,
{
    fn ser_bin(&self, s: &mut Vec<u8>) { panic!("STUB: not implemented") }
}

impl<T, const N: usize> SerBin for [T; N]
where
    T: SerBin,
{
    #[inline(always)]
    fn ser_bin(&self, s: &mut Vec<u8>) { panic!("STUB: not implemented") }
}

impl<T, const N: usize> DeBin for [T; N]
where
    T: DeBin,
{
    fn de_bin(o: &mut usize, d: &[u8]) -> Result<Self, DeBinErr> { panic!("STUB: not implemented") }
}

impl SerBin for () {
    #[inline(always)]
    fn ser_bin(&self, _s: &mut Vec<u8>) { panic!("STUB: not implemented") }
}

impl DeBin for () {
    #[inline(always)]
    fn de_bin(_o: &mut usize, _d: &[u8]) -> Result<Self, DeBinErr> { panic!("STUB: not implemented") }
}

impl<A, B> SerBin for (A, B)
where
    A: SerBin,
    B: SerBin,
{
    fn ser_bin(&self, s: &mut Vec<u8>) { panic!("STUB: not implemented") }
}

impl<A, B> DeBin for (A, B)
where
    A: DeBin,
    B: DeBin,
{
    fn de_bin(o: &mut usize, d: &[u8]) -> Result<(A, B), DeBinErr> { panic!("STUB: not implemented") }
}

impl<A, B, C> SerBin for (A, B, C)
where
    A: SerBin,
    B: SerBin,
    C: SerBin,
{
    fn ser_bin(&self, s: &mut Vec<u8>) { panic!("STUB: not implemented") }
}

impl<A, B, C> DeBin for (A, B, C)
where
    A: DeBin,
    B: DeBin,
    C: DeBin,
{
    fn de_bin(o: &mut usize, d: &[u8]) -> Result<(A, B, C), DeBinErr> { panic!("STUB: not implemented") }
}

impl<A, B, C, D> SerBin for (A, B, C, D)
where
    A: SerBin,
    B: SerBin,
    C: SerBin,
    D: SerBin,
{
    fn ser_bin(&self, s: &mut Vec<u8>) { panic!("STUB: not implemented") }
}

impl<A, B, C, D> DeBin for (A, B, C, D)
where
    A: DeBin,
    B: DeBin,
    C: DeBin,
    D: DeBin,
{
    fn de_bin(o: &mut usize, d: &[u8]) -> Result<(A, B, C, D), DeBinErr> { panic!("STUB: not implemented") }
}

#[cfg(feature = "std")]
impl<K, V> SerBin for std::collections::HashMap<K, V>
where
    K: SerBin,
    V: SerBin,
{
    fn ser_bin(&self, s: &mut Vec<u8>) { panic!("STUB: not implemented") }
}

#[cfg(feature = "std")]
impl<K, V> DeBin for std::collections::HashMap<K, V>
where
    K: DeBin + core::cmp::Eq + core::hash::Hash,
    V: DeBin,
{
    fn de_bin(o: &mut usize, d: &[u8]) -> Result<Self, DeBinErr> { panic!("STUB: not implemented") }
}

impl<K, V> SerBin for BTreeMap<K, V>
where
    K: SerBin,
    V: SerBin,
{
    fn ser_bin(&self, s: &mut Vec<u8>) { panic!("STUB: not implemented") }
}

impl<K, V> DeBin for BTreeMap<K, V>
where
    K: DeBin + core::cmp::Eq + Ord,
    V: DeBin,
{
    fn de_bin(o: &mut usize, d: &[u8]) -> Result<Self, DeBinErr> { panic!("STUB: not implemented") }
}

impl<T> SerBin for Box<T>
where
    T: SerBin,
{
    fn ser_bin(&self, s: &mut Vec<u8>) { panic!("STUB: not implemented") }
}

impl<T> DeBin for Box<T>
where
    T: DeBin,
{
    fn de_bin(o: &mut usize, d: &[u8]) -> Result<Box<T>, DeBinErr> { panic!("STUB: not implemented") }
}

impl SerBin for Duration {
    fn ser_bin(&self, s: &mut Vec<u8>) { panic!("STUB: not implemented") }
}

impl DeBin for Duration {
    fn de_bin(o: &mut usize, d: &[u8]) -> Result<Duration, DeBinErr> { panic!("STUB: not implemented") }
}

#[cfg(feature = "std")]
impl SerBin for std::time::SystemTime {
    fn ser_bin(&self, s: &mut Vec<u8>) { panic!("STUB: not implemented") }
}

#[cfg(feature = "std")]
impl DeBin for std::time::SystemTime {
    fn de_bin(o: &mut usize, d: &[u8]) -> Result<std::time::SystemTime, DeBinErr> { panic!("STUB: not implemented") }
}
