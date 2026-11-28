use crate::block_definitions::*;
use crate::osm_parser::ProcessedNode;
use crate::world_editor::WorldEditor;

pub fn generate_doors(editor: &mut WorldEditor, element: &ProcessedNode) {
    // Check if the element is a door or entrance
    if element.tags.contains_key("door") || element.tags.contains_key("entrance") {
        // Check for the "level" tag and skip doors that are not at ground level
        if let Some(level_str) = element.tags.get("level") {
            if let Ok(level) = level_str.parse::<i32>() {
                if level != 0 {
                    return; // Skip doors not on ground level
                }
            }
        }

        let x: i32 = element.x;
        let z: i32 = element.z;
        // The building it belongs to stepped its wall in and set the door there.
        if editor.door_stepped_in(x, z) {
            return;
        }

        // Set the ground block and the door blocks
        editor.set_block(GRAY_CONCRETE, x, 0, z, None, None);
        let y = editor.get_absolute_y(x, 1, z);
        // Only into open space, whole: a building's own door or wall here wins.
        if !editor.block_exists_absolute(x, y, z) && !editor.block_exists_absolute(x, y + 1, z) {
            editor.place_door(DARK_OAK_DOOR_LOWER, "north", "left", x, y, z);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coordinate_system::cartesian::XZBBox;
    use crate::coordinate_system::geographic::LLBBox;
    use crate::world_editor::is_door;
    use std::collections::HashMap;

    fn door_node(x: i32, z: i32) -> ProcessedNode {
        ProcessedNode {
            id: 1,
            tags: HashMap::from([("door".to_string(), "yes".to_string())]),
            x,
            z,
        }
    }

    #[test]
    fn a_door_node_leaves_what_already_stands_there() {
        let xzbbox = XZBBox::rect_from_min_max(0, 0, 63, 63).unwrap();
        let llbbox = LLBBox::new(54.6, 9.9, 54.61, 9.91).unwrap();
        let mut editor = WorldEditor::new(std::env::temp_dir(), &xzbbox, llbbox);
        let y = editor.get_absolute_y(10, 1, 10);
        // A building's own door, set the way it faces, and a wall a little further on.
        editor.place_door(BIRCH_DOOR, "east", "left", 10, y, 10);
        editor.set_block_absolute(STONE_BRICKS, 20, y + 1, 20, None, None);

        generate_doors(&mut editor, &door_node(10, 10));
        generate_doors(&mut editor, &door_node(20, 20));

        let props = format!("{:?}", editor.block_properties_absolute(10, y, 10));
        assert!(props.contains("east"), "the building's door kept: {props}");
        let door = |y| editor.get_block_absolute(20, y, 20).is_some_and(is_door);
        assert!(!door(y) && !door(y + 1), "no lone half under the wall");

        // On open ground the door goes in whole.
        generate_doors(&mut editor, &door_node(30, 30));
        let whole = |y| editor.get_block_absolute(30, y, 30).is_some_and(is_door);
        assert!(whole(y) && whole(y + 1));
    }
}
