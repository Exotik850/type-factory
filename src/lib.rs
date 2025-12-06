#![feature(core_intrinsics)]

mod processor;
mod recipe;
mod resource;
mod time;

pub(crate) mod sealed {
    pub trait Sealed {}
}

pub mod prelude {
    pub use crate::processor::RecipeContainer;
    pub use crate::recipe::Recipe;
    pub use crate::resource::{Ingredient, Res, ResBundle};
    pub use crate::time::Time;
}

#[macro_export]
macro_rules! ingredient {
    ($name:ident) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        struct $name;
        impl $crate::resource::Ingredient for $name {}
        impl $crate::sealed::Sealed for $name {}
    };
}

#[cfg(test)]
mod tests {
    use super::ingredient;
    use super::prelude::*;

    ingredient!(IronOre);
    ingredient!(IronIngot);
    ingredient!(Coal);
    ingredient!(Steel);

    // A simple 1-to-1 recipe: 1 IronOre -> 1 IronIngot
    struct SmeltIron;

    impl Recipe for SmeltIron {
        type Inputs = Res<IronOre>;
        type Outputs = Res<IronIngot>;

        const REQUIRED_INPUTS: Res<IronOre> = Res::with_count(1);
        const PRODUCED_OUTPUTS: Res<IronIngot> = Res::with_count(1);
    }

    // A many-to-one recipe: 2 IronIngot + 1 Coal -> 1 Steel
    struct MakeSteel;

    impl Recipe for MakeSteel {
        type Inputs = (Res<IronIngot>, Res<Coal>);
        type Outputs = Res<Steel>;

        const REQUIRED_INPUTS: (Res<IronIngot>, Res<Coal>) =
            (Res::with_count(2), Res::with_count(1));
        const PRODUCED_OUTPUTS: Res<Steel> = Res::with_count(1);
    }
}
