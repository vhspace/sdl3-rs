use sdl3::filesystem::{EnumerationResult, Folder, PathType};
use sdl3::gpu::{IndexElementSize, LoadOp, StoreOp, TransferBufferUsage};
use sdl3::properties::{Properties, PropertyType, Setter};
use sdl3::render::{LogicalPresentation, ScaleMode};
use sdl3::sys;

#[test]
fn scale_mode_round_trips() {
    for mode in [ScaleMode::Nearest, ScaleMode::Linear, ScaleMode::PixelArt] {
        assert_eq!(
            ScaleMode::try_from(sys::surface::SDL_ScaleMode::from(mode)),
            Ok(mode)
        );
    }
}

#[test]
fn logical_presentation_round_trips() {
    for mode in [
        LogicalPresentation::Disabled,
        LogicalPresentation::Stretch,
        LogicalPresentation::Letterbox,
        LogicalPresentation::Overscan,
        LogicalPresentation::IntegerScale,
    ] {
        let raw = sys::render::SDL_RendererLogicalPresentation::from(mode);
        assert_eq!(LogicalPresentation::from(raw), mode);
    }
}

#[test]
fn property_types_are_reported() {
    let props = Properties::new().unwrap();
    props.set("boolean", true).unwrap();
    props.set("float", 1.5_f32).unwrap();
    props.set("number", 42_i64).unwrap();
    props.set("string", "text").unwrap();

    assert_eq!(props.get_type("boolean").unwrap(), PropertyType::Boolean);
    assert_eq!(props.get_type("float").unwrap(), PropertyType::Float);
    assert_eq!(props.get_type("number").unwrap(), PropertyType::Number);
    assert_eq!(props.get_type("string").unwrap(), PropertyType::String);
    assert_eq!(props.get_type("missing").unwrap(), PropertyType::Invalid);
}

/// Code written against the old re-exports of SDL's types still compiles.
#[test]
#[allow(deprecated)]
fn old_names_still_work() {
    assert_eq!(LoadOp::DONT_CARE, LoadOp::DontCare);
    assert_eq!(StoreOp::RESOLVE_AND_STORE, StoreOp::ResolveAndStore);
    assert_eq!(IndexElementSize::_16BIT, IndexElementSize::U16);
    assert_eq!(TransferBufferUsage::DOWNLOAD, TransferBufferUsage::Download);
    assert_eq!(EnumerationResult::SUCCESS, EnumerationResult::Success);
    assert_eq!(Folder::SAVEDGAMES, Folder::SavedGames);

    // The old names work as patterns too.
    assert!(matches!(PathType::File, PathType::FILE));
}
