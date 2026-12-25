//! The sheet's plan of a product (master plan sheet §4.3). DS6 holds only why a view is not drawn.

/// Why a view is not drawn now (MC-DI12). Derived when it is read, never stored: a stored state
/// would outlive the value that ends it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ViewWait {
    /// Its "Drawn at" is not confirmed (§32B point 2).
    NotSet,
    /// Its lines do not fit the sheet (reserved: DS7 finds it).
    TooManyLines,
    /// Its container (shooting number) has no photo.
    WaitingForShot(i64),
    /// The attribute keys of its "Drawn at" without a value, in guide order, each once.
    WaitingForValues(Vec<String>),
}
