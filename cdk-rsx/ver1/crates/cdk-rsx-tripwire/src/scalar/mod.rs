use crate::Error;

mod sealed {
    pub trait Scalar {}
}

/// A supported fixed-width scalar or inline byte array in the compiled fixed area.
/// Integers are little-endian, byte arrays are copied directly and bool is 0/1.
pub trait Scalar: sealed::Scalar + Copy {
    /// Number of bytes in the fixed area.
    const WIDTH: usize;

    /// Read exactly this scalar's bytes, checking its primitive representation.
    fn read_le(bytes: &[u8]) -> Result<Self, Error>;

    /// Write exactly this scalar's bytes into initialized storage.
    fn write_le(self, bytes: &mut [u8]) -> Result<(), Error>;
}

/// A fixed scalar for which every bit pattern is valid.
/// Only the sealed integer and inline-byte-array implementations qualify.
/// Booleans retain their separate checked primitive read.
pub trait FixedScalar: Scalar {}

macro_rules! integers {
    ($($integer:ty),* $(,)?) => {$(
        impl sealed::Scalar for $integer {}
        impl FixedScalar for $integer {}
        impl Scalar for $integer {
            const WIDTH: usize = core::mem::size_of::<Self>();

            #[inline]
            fn read_le(bytes: &[u8]) -> Result<Self, Error> {
                let bytes = bytes.try_into().map_err(|_| Error::Bounds)?;
                Ok(Self::from_le_bytes(bytes))
            }

            #[inline]
            fn write_le(self, bytes: &mut [u8]) -> Result<(), Error> {
                let output: &mut [u8; core::mem::size_of::<Self>()] =
                    bytes.try_into().map_err(|_| Error::Bounds)?;
                *output = self.to_le_bytes();
                Ok(())
            }
        }
    )*};
}

integers!(u8, u16, u32, u64, u128, i8, i16, i32, i64, i128);

impl sealed::Scalar for bool {}
impl Scalar for bool {
    const WIDTH: usize = 1;

    fn read_le(bytes: &[u8]) -> Result<Self, Error> {
        match bytes {
            [0] => Ok(false),
            [1] => Ok(true),
            [_] => Err(Error::InvalidBool),
            _ => Err(Error::Bounds),
        }
    }

    fn write_le(self, bytes: &mut [u8]) -> Result<(), Error> {
        let [byte] = bytes else {
            return Err(Error::Bounds);
        };
        *byte = u8::from(self);
        Ok(())
    }
}

impl<const N: usize> sealed::Scalar for [u8; N] {}
impl<const N: usize> FixedScalar for [u8; N] {}
impl<const N: usize> Scalar for [u8; N] {
    const WIDTH: usize = N;

    #[inline]
    fn read_le(bytes: &[u8]) -> Result<Self, Error> {
        bytes.try_into().map_err(|_| Error::Bounds)
    }

    fn write_le(self, bytes: &mut [u8]) -> Result<(), Error> {
        let output: &mut [u8; N] = bytes.try_into().map_err(|_| Error::Bounds)?;
        *output = self;
        Ok(())
    }
}
