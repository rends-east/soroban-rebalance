use soroban_sdk::contracterror;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    /// Feed timestamp is older than the configured max age.
    StalePrice = 3,
    /// Price moved more than the configured max deviation between readings.
    DeviationTooHigh = 4,
    /// The oracle returned no data for the requested asset.
    NoData = 5,
    /// Returned by code paths that are scaffolded but not yet implemented.
    NotImplemented = 99,
}
