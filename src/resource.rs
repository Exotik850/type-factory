use std::{intrinsics::type_id_eq, marker::PhantomData};

use crate::sealed::Sealed;

/// Marker trait for types that can be used as ingredients
pub trait Ingredient {}

/// A storage slot that tracks the count of a specific ingredient type
#[derive(Debug, PartialEq, Eq)]
pub struct Res<T> {
    count: usize,
    _marker: PhantomData<T>,
}

impl<T: Ingredient + Sealed> Default for Res<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Res<T> {
    pub(crate) const fn with_count(count: usize) -> Self {
        Self {
            count,
            _marker: PhantomData,
        }
    }

    pub const fn count(&self) -> usize {
        self.count
    }

    pub const fn insert(&mut self, amount: Res<T>) {
        self.count = self.count.saturating_add(amount.count);
    }

    pub const fn try_extract(&mut self, amount: usize) -> Option<Res<T>> {
        if self.count >= amount {
            self.count -= amount;
            Some(Res::with_count(amount))
        } else {
            None
        }
    }

    pub const fn extract_all(&mut self) -> Res<T> {
        let amount = self.count;
        self.count = 0;
        Res::with_count(amount)
    }

    pub const fn has(&self, amount: usize) -> bool {
        self.count >= amount
    }
}

impl<T: Ingredient + Sealed> Res<T> {
    pub const fn new() -> Self {
        Self {
            count: 0,
            _marker: PhantomData,
        }
    }
}

/// A bundle of ingredient slots - can be a single slot or tuple of slots.
/// This trait enables many-to-many recipes by allowing multiple input/output types.
pub trait ResBundle: Default {
    /// Check if all slots have at least the required amounts
    fn can_craft(&self, required: &Self) -> usize;

    /// Try to consume the required amounts from all slots. Returns true if successful.
    fn try_consume(&mut self, required: &Self) -> bool;

    /// Add the given amounts to all slots
    fn add(&mut self, amounts: Self);

    /// Check if all slots are empty
    fn is_empty(&self) -> bool;
}

// Implement SlotBundle for a single Slot
impl<T: Ingredient + Sealed> ResBundle for Res<T> {
    fn can_craft(&self, required: &Self) -> usize {
        self.count / required.count
    }

    fn try_consume(&mut self, required: &Self) -> bool {
        if self.count >= required.count {
            self.count -= required.count;
            true
        } else {
            false
        }
    }

    fn add(&mut self, amounts: Self) {
        self.count = self.count.saturating_add(amounts.count);
    }

    fn is_empty(&self) -> bool {
        self.count == 0
    }
}

/// Trait to insert an ingredient into a bundle of slots
///
/// This allows adding ingredients to the correct slot in a bundle
/// based on the ingredient type.
///
/// TODO: Right now this uses TypeId comparisons which is not ideal,
/// as it relies on runtime type information. A better approach would be
/// to use associated types or a more type-safe method to map ingredients
/// to their corresponding slots in the bundle.
pub trait Insert {
    fn insert_into<T: 'static>(&mut self, amount: Res<T>);
}

impl<T: Ingredient + Sealed + 'static> Insert for Res<T> {
    fn insert_into<U: 'static>(&mut self, amount: Res<U>) {
        if std::any::TypeId::of::<T>() == std::any::TypeId::of::<U>() {
            let amount = Res::with_count(amount.count);
            self.insert(amount);
        }
    }
}

const fn type_eq<A: 'static, B: 'static>() -> bool {
    type_id_eq(std::any::TypeId::of::<A>(), std::any::TypeId::of::<B>())
}

/// Trait to extract an ingredient from a bundle of slots
///
/// This allows removing ingredients from the correct slot in a bundle
/// based on the ingredient type.
///
/// TODO: Similar to Insert, this currently uses TypeId comparisons.
pub trait Extract {
    fn extract_from<T: 'static>(&mut self, amount: usize) -> Option<Res<T>>;
}

impl<T: Ingredient + Sealed + 'static> Extract for Res<T> {
    fn extract_from<U: 'static>(&mut self, amount: usize) -> Option<Res<U>> {
        if std::any::TypeId::of::<T>() == std::any::TypeId::of::<U>() {
            let extracted = self.try_extract(amount)?;
            Some(Res::with_count(extracted.count))
        } else {
            None
        }
    }
}

/// Macro to implement SlotBundle for tuples of slots
macro_rules! impl_slot_bundle_for_tuple {
    ($($idx:tt : $T:ident),+) => {
        impl<$($T: $crate::resource::Ingredient + $crate::sealed::Sealed),+> $crate::resource::ResBundle for ($($crate::resource::Res<$T>,)+) {
            fn can_craft(&self, required: &Self) -> usize {
                // We need each Slots amount divided by required amount, and take the minimum
                // we should never divide by zero since required amounts should always be > 0
                usize::MAX $(.min(self.$idx.count() / required.$idx.count()))+
            }

            fn try_consume(&mut self, required: &Self) -> bool {
                if $(self.$idx.has(required.$idx.count()))&&+ {
                    $(self.$idx.try_extract(required.$idx.count());)+
                    true
                } else {
                    false
                }
            }

            fn add(&mut self, amounts: Self) {
                $(self.$idx.add(amounts.$idx);)+
            }

            fn is_empty(&self) -> bool {
                $(self.$idx.is_empty())&&+
            }
        }

        impl<$($T: $crate::resource::Ingredient + $crate::sealed::Sealed + 'static),+> $crate::resource::Insert for ($($crate::resource::Res<$T>,)+) {
            fn insert_into<T: 'static>(&mut self, amount: $crate::resource::Res<T>) {
                $(
                    if type_eq::<T, $T>() {
                        let amount = $crate::resource::Res::with_count(amount.count);
                        self.$idx.insert(amount);
                        return;
                    }
                )+
            }
        }

        impl<$($T: $crate::resource::Ingredient + $crate::sealed::Sealed + 'static),+> $crate::resource::Extract for ($($crate::resource::Res<$T>,)+) {
            fn extract_from<U: 'static>(&mut self, amount: usize) -> Option<$crate::resource::Res<U>> {
                $(
                    if type_eq::<U, $T>() {
                        let extracted = self.$idx.try_extract(amount)?;
                        return Some($crate::resource::Res::with_count(extracted.count));
                    }
                )+
                None
            }
        }
    };
}

// Implement SlotBundle for tuples of 2-8 slots
impl_slot_bundle_for_tuple!(0: A, 1: B);
impl_slot_bundle_for_tuple!(0: A, 1: B, 2: C);
impl_slot_bundle_for_tuple!(0: A, 1: B, 2: C, 3: D);
impl_slot_bundle_for_tuple!(0: A, 1: B, 2: C, 3: D, 4: E);
impl_slot_bundle_for_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F);
impl_slot_bundle_for_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G);
impl_slot_bundle_for_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G, 7: H);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ingredient;
    ingredient!(Iron);
    ingredient!(Coal);

    #[test]
    fn test_res_slot() {
        let mut slot: Res<Iron> = Res::new();
        assert_eq!(slot.count(), 0);
        slot.insert(Res::with_count(5));
        assert_eq!(slot.count(), 5);
        assert!(slot.has(3));
        assert!(!slot.has(6));
        let extracted = slot.try_extract(3).unwrap();
        assert_eq!(extracted.count(), 3);
        assert_eq!(slot.count(), 2);
        let all = slot.extract_all();
        assert_eq!(all.count(), 2);
        assert_eq!(slot.count(), 0);
    }

    #[test]
    fn test_res_bundle_tuple() {
        let mut bundle: (Res<Iron>, Res<Coal>) = (Res::new(), Res::new());
        bundle.insert_into(Res::<Iron>::with_count(3));
        bundle.insert_into(Res::<Coal>::with_count(2));
        assert_eq!(bundle.0.count(), 3);
        assert_eq!(bundle.1.count(), 2);
        let required = (Res::<Iron>::with_count(2), Res::<Coal>::with_count(1));
        assert_eq!(bundle.can_craft(&required), 1);
        assert!(bundle.try_consume(&required));
        assert_eq!(bundle.0.count(), 1);
        assert_eq!(bundle.1.count(), 1);
    }
}
