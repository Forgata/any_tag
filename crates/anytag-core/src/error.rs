use core::fmt;

/// Categories of invalid caller-provided input.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvalidInputKind {
    /// The coordinate range is invalid.
    CoordinateRange,
    /// The byte length is incorrect.
    ByteLength { expected: usize, actual: usize },
    /// The input representation is malformed.
    MalformedRepresentation,
}

/// Categories of failures while applying an operation to current state.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StateTransitionKind {
    /// A counter has reached the maximum representable value.
    CounterExhausted,
}

/// Categories of cryptographic material that cannot be used for an operation.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvalidKeyMaterialKind {
    /// Invalid elliptic curve point.
    InvalidCurvePoint,

    /// Scalar outside the permitted range.
    ScalarOutOfRange,

    /// Invalid key representation.
    InvalidKeyRepresentation,
}

/// Categories of failures encountered while performing a cryptographic operation.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CryptoOperationKind {
    /// Authenticated decryption fails.
    AuthenticationFailure,

    /// A cryptographic backend reports an operational failure.
    BackendFailure,
}

/// Categories of failures when representing data in an encoding.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncodingKind {
    /// Payload exceeds the permitted size.
    PayloadTooLarge,

    /// Field cannot fit its specified representation.
    FieldOutOfRange,

    /// Invalid protocol-specific field combination.
    InvalidFieldCombination,
}

/// Categories of requested functionality that is unavailable.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnsupportedKind {
    /// An encoder isn't implemented.
    EncoderNotImplemented,

    /// A platform cannot provide a required capability.
    PlatformCapabilityNotAvailable,

    /// A requested protocol feature isn't available.
    ProtocolFeatureNotAvailable,
}

/// The error returned when an anytag-core operation cannot be completed.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// The caller supplied data that violates an API requirement.
    InvalidInput(InvalidInputKind),
    /// A valid state transition cannot be completed.
    StateTransition(StateTransitionKind),
    /// Cryptographic material doesn't satisfy the requirements of the operation.
    InvalidKeyMaterial(InvalidKeyMaterialKind),
    /// A cryptographic operation cannot complete successfully.
    CryptoOperation(CryptoOperationKind),
    /// Data cannot be represented in the requested wire format.
    Encoding(EncodingKind),
    /// The requested feature or operation isn't supported.
    Unsupported(UnsupportedKind),
}

/// The result of an anytag-core operation.
///
/// The error type is [`Error`].
pub type Result<T> = core::result::Result<T, Error>;

impl fmt::Display for InvalidInputKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CoordinateRange => write!(f, "invalid coordinate range"),
            Self::ByteLength { expected, actual } => write!(
                f,
                "incorrect byte length: expected {}, got {}",
                expected, actual
            ),
            Self::MalformedRepresentation => write!(f, "malformed input"),
        }
    }
}

impl fmt::Display for StateTransitionKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CounterExhausted => write!(f, "counter exhausted"),
        }
    }
}

impl fmt::Display for InvalidKeyMaterialKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidCurvePoint => write!(f, "invalid curve point"),
            Self::ScalarOutOfRange => write!(f, "scalar out of range"),
            Self::InvalidKeyRepresentation => write!(f, "invalid key representation"),
        }
    }
}

impl fmt::Display for CryptoOperationKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AuthenticationFailure => write!(f, "authentication failure"),
            Self::BackendFailure => write!(f, "backend failure"),
        }
    }
}

impl fmt::Display for EncodingKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PayloadTooLarge => write!(f, "payload too large"),
            Self::FieldOutOfRange => write!(f, "field out of range"),
            Self::InvalidFieldCombination => write!(f, "invalid field combination"),
        }
    }
}

impl fmt::Display for UnsupportedKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EncoderNotImplemented => write!(f, "encoder not implemented"),
            Self::PlatformCapabilityNotAvailable => write!(f, "platform capability not available"),
            Self::ProtocolFeatureNotAvailable => write!(f, "protocol feature not available"),
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput(kind) => write!(f, "invalid input: {}", kind),
            Self::StateTransition(kind) => write!(f, "state transition error: {}", kind),
            Self::InvalidKeyMaterial(kind) => write!(f, "invalid key material: {}", kind),
            Self::CryptoOperation(kind) => write!(f, "crypto operation error: {}", kind),
            Self::Encoding(kind) => write!(f, "encoding error: {}", kind),
            Self::Unsupported(kind) => write!(f, "unsupported feature: {}", kind),
        }
    }
}

impl core::error::Error for Error {}
