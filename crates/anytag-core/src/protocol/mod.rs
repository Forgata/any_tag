//! Target advertisement protocol identifiers.

/// Identifies an advertisement format or ecosystem protocol.
///
/// This type describes *which* protocol is being referenced. It does not
/// guarantee that the current device's hardware supports transmitting it

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub enum ProtocolId {
    /// Apple Find My protocol.
    AppleFindMy,

    /// Google Find Hub protocol.
    GoogleFindHub,
}
