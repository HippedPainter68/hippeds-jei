//! Layout for the open crafting menu. Inventory and table both have 46 slots.
use crate::model::Recipe;
use mod_api::{ClientHost, MenuSlotKind, ScreenView};

pub(crate) fn grid_side(host: &dyn ClientHost, view: &ScreenView<'_>) -> usize {
    if view.id != "inventory" {
        return 0;
    }
    match view.menu {
        Some("minecraft:crafting" | "minecraft:crafter_3x3") => 3,
        Some(_) => 0,
        None => {
            let kinds = host
                .local_player()
                .and_then(|p| p.container_menu(host))
                .and_then(|m| m.slot_kinds(host));
            match kinds {
                Some(slots) => side_for_slots(&slots),
                None if view.slots == 46 && view.title.is_none() => 2,
                None => 0,
            }
        }
    }
}

fn side_for_slots(slots: &[MenuSlotKind]) -> usize {
    match slots
        .iter()
        .filter(|s| **s == MenuSlotKind::CraftingGrid)
        .count()
    {
        4 => 2,
        9 => 3,
        _ => 0,
    }
}

pub(crate) fn fits_inventory(recipe: &Recipe) -> bool {
    if recipe.shapeless {
        // Special recipes may already be padded with empty cells to 3x3.
        recipe.inputs.iter().filter(|s| !s.is_empty()).count() <= 4
    } else {
        (1..=2).contains(&recipe.width) && (1..=2).contains(&recipe.height)
    }
}

pub(crate) fn inventory_cell(recipe: &Recipe, slot: usize) -> usize {
    if recipe.shapeless {
        recipe.inputs[..slot]
            .iter()
            .filter(|s| !s.is_empty())
            .count()
    } else {
        let w = recipe.width as usize;
        slot / w * 2 + slot % w
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Stack;

    #[test]
    fn distinguishes_menus_with_the_same_slot_count() {
        let mut slots = vec![MenuSlotKind::Other; 46];
        assert_eq!(side_for_slots(&slots), 0);
        slots[1..5].fill(MenuSlotKind::CraftingGrid);
        assert_eq!(side_for_slots(&slots), 2);
        slots[5..10].fill(MenuSlotKind::CraftingGrid);
        assert_eq!(side_for_slots(&slots), 3);
    }

    #[test]
    fn inventory_preserves_shape_and_packs_shapeless_stacks() {
        let item = vec![Stack::one(1)];
        let mut r = Recipe {
            width: 1,
            height: 2,
            inputs: vec![item.clone(); 2],
            ..Recipe::default()
        };
        assert!(fits_inventory(&r));
        assert_eq!(inventory_cell(&r, 1), 2);
        r.width = 3;
        assert!(!fits_inventory(&r));
        r.width = 2;
        r.height = 3;
        assert!(!fits_inventory(&r));
        r.shapeless = true;
        r.inputs = vec![
            item.clone(),
            item.clone(),
            vec![],
            item.clone(),
            item.clone(),
        ];
        assert!(fits_inventory(&r));
        assert_eq!(inventory_cell(&r, 4), 3);
        r.inputs.push(item);
        assert!(!fits_inventory(&r));
    }
}
