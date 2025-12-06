use crate::{
    recipe::Recipe,
    resource::{Ingredient, Insert, Res, ResBundle},
    sealed::Sealed,
    time::Time,
};

/// A container that manages the storage and processing of a recipe.
/// It holds input and output slots and can execute the recipe when inputs are available.
pub struct RecipeContainer<R: Recipe> {
    last_updated: u128,
    inputs: R::Inputs,
    _marker: std::marker::PhantomData<R>,
}

impl<R: Recipe + Sealed> RecipeContainer<R> {
    pub(crate) fn new(time: &Time) -> Self {
        Self {
            last_updated: time.now(),
            inputs: R::Inputs::default(),
            _marker: std::marker::PhantomData,
        }
    }

    /// Get a reference to the input slots
    pub fn inputs(&self) -> &R::Inputs {
        &self.inputs
    }

    /// Get a mutable reference to the input slots
    pub fn inputs_mut(&mut self) -> &mut R::Inputs {
        &mut self.inputs
    }

    pub fn advance(&mut self, time: &Time) -> Option<R::Outputs> {
        if self.inputs.can_craft(&R::REQUIRED_INPUTS) == 0 {
            return None;
        }
        let now = time.now();
        if now.saturating_sub(self.last_updated) < R::TIME {
            return None;
        }
        self.last_updated = now;
        let mut out = R::Outputs::default();
        while self.inputs.try_consume(&R::REQUIRED_INPUTS) {
            out.add(R::PRODUCED_OUTPUTS);
        }
        Some(out)
    }

    pub fn can_craft(&self) -> usize {
        self.inputs.can_craft(&R::REQUIRED_INPUTS)
    }
}

pub trait HandmadeRecipe {}

/// A simple function to craft a recipe manually, consuming inputs and producing outputs.
///
/// This consumes as many times as possible based on the available inputs,
/// advancing the provided `Time` by the recipe's time for each craft.
pub fn craft<R: Recipe + HandmadeRecipe + Sealed>(
    input: &mut R::Inputs,
    time: &mut Time,
) -> Option<R::Outputs> {
    if input.can_craft(&R::REQUIRED_INPUTS) == 0 {
        return None;
    }
    let mut out = R::Outputs::default();
    while input.try_consume(&R::REQUIRED_INPUTS) {
        time.advance_by(R::TIME);
        out.add(R::PRODUCED_OUTPUTS);
    }
    Some(out)
}

pub trait FurnaceRecipe {}
struct Furnace<R: Recipe + FurnaceRecipe> {
    container: RecipeContainer<R>,
}
impl<R> std::ops::Deref for Furnace<R>
where
    R: Recipe + FurnaceRecipe,
{
    type Target = RecipeContainer<R>;
    fn deref(&self) -> &Self::Target {
        &self.container
    }
}
impl<R> std::ops::DerefMut for Furnace<R>
where
    R: Recipe + FurnaceRecipe,
{
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.container
    }
}

pub trait AssemblerRecipe {}
struct Assembler<R: Recipe + AssemblerRecipe> {
    container: RecipeContainer<R>,
}
