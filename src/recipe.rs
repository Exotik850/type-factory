use crate::resource::{Insert, ResBundle};

/// A recipe defines what inputs are required and what outputs are produced.
/// Implement this trait for your recipe types.
pub trait Recipe {
    /// The bundle of input slot types (e.g., `Slot<Iron>` or `(Slot<Iron>, Slot<Coal>)`)
    type Inputs: ResBundle + Insert;

    /// The bundle of output slot types
    type Outputs: ResBundle;

    /// The time required to complete one craft
    const TIME: u128 = 0;

    /// Required inputs for one crafting operation
    const REQUIRED_INPUTS: Self::Inputs;
    /// Outputs produced from one crafting operation
    const PRODUCED_OUTPUTS: Self::Outputs;
}
