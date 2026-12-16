//! Where core reads the owner's trusted fields and texts (UCi; book 08A §7B, 08B MC-A10 amended).
//! Core cannot read the research settings itself, so publishing asks this port once per
//! confirmation.
use crate::mechanisms::review::TrustedKeys;

pub trait TrustSource: Send + Sync {
    /// The trusted keys as configured now (`Default` = nothing trusted).
    fn trusted(&self) -> TrustedKeys;
}
