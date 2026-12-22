//! Google Material Icons Outlined (24 px). See icons/LICENSE.

#[derive(Clone, Copy)]
pub enum Icon {
    Add,
    ArrowDown,
    ArrowRedo,
    ArrowUndo,
    ArrowUp,
    Brush,
    Build,
    Checkmark,
    CheckmarkCircle,
    ChevronBack,
    ChevronDown,
    ChevronForward,
    ChevronUp,
    Close,
    CloseCircle,
    CloudDone,
    CloudUpload,
    ColorPalette,
    Contrast,
    Copy,
    Create,
    DocumentOutline,
    Download,
    Ellipse,
    Expand,
    Eye,
    Flash,
    FolderOpen,
    Grid,
    Image,
    Images,
    InformationCircle,
    Layers,
    Moon,
    Move,
    Open,
    Pencil,
    Play,
    Refresh,
    Remove,
    Resize,
    Save,
    Search,
    Settings,
    Sparkles,
    Square,
    Stop,
    Sunny,
    SwapHorizontal,
    Sync,
    Text,
    Time,
    Trash,
}
impl Icon {
    pub fn markup(self) -> &'static str {
        match self {
            Icon::Add => include_str!("../icons/Add.svg"),
            Icon::ArrowDown => include_str!("../icons/ArrowDown.svg"),
            Icon::ArrowRedo => include_str!("../icons/ArrowRedo.svg"),
            Icon::ArrowUndo => include_str!("../icons/ArrowUndo.svg"),
            Icon::ArrowUp => include_str!("../icons/ArrowUp.svg"),
            Icon::Brush => include_str!("../icons/Brush.svg"),
            Icon::Build => include_str!("../icons/Build.svg"),
            Icon::Checkmark => include_str!("../icons/Checkmark.svg"),
            Icon::CheckmarkCircle => include_str!("../icons/CheckmarkCircle.svg"),
            Icon::ChevronBack => include_str!("../icons/ChevronBack.svg"),
            Icon::ChevronDown => include_str!("../icons/ChevronDown.svg"),
            Icon::ChevronForward => include_str!("../icons/ChevronForward.svg"),
            Icon::ChevronUp => include_str!("../icons/ChevronUp.svg"),
            Icon::Close => include_str!("../icons/Close.svg"),
            Icon::CloseCircle => include_str!("../icons/CloseCircle.svg"),
            Icon::CloudDone => include_str!("../icons/CloudDone.svg"),
            Icon::CloudUpload => include_str!("../icons/CloudUpload.svg"),
            Icon::ColorPalette => include_str!("../icons/ColorPalette.svg"),
            Icon::Contrast => include_str!("../icons/Contrast.svg"),
            Icon::Copy => include_str!("../icons/Copy.svg"),
            Icon::Create => include_str!("../icons/Create.svg"),
            Icon::DocumentOutline => include_str!("../icons/DocumentOutline.svg"),
            Icon::Download => include_str!("../icons/Download.svg"),
            Icon::Ellipse => include_str!("../icons/Ellipse.svg"),
            Icon::Expand => include_str!("../icons/Expand.svg"),
            Icon::Eye => include_str!("../icons/Eye.svg"),
            Icon::Flash => include_str!("../icons/Flash.svg"),
            Icon::FolderOpen => include_str!("../icons/FolderOpen.svg"),
            Icon::Grid => include_str!("../icons/Grid.svg"),
            Icon::Image => include_str!("../icons/Image.svg"),
            Icon::Images => include_str!("../icons/Images.svg"),
            Icon::InformationCircle => include_str!("../icons/InformationCircle.svg"),
            Icon::Layers => include_str!("../icons/Layers.svg"),
            Icon::Moon => include_str!("../icons/Moon.svg"),
            Icon::Move => include_str!("../icons/Move.svg"),
            Icon::Open => include_str!("../icons/Open.svg"),
            Icon::Pencil => include_str!("../icons/Pencil.svg"),
            Icon::Play => include_str!("../icons/Play.svg"),
            Icon::Refresh => include_str!("../icons/Refresh.svg"),
            Icon::Remove => include_str!("../icons/Remove.svg"),
            Icon::Resize => include_str!("../icons/Resize.svg"),
            Icon::Save => include_str!("../icons/Save.svg"),
            Icon::Search => include_str!("../icons/Search.svg"),
            Icon::Settings => include_str!("../icons/Settings.svg"),
            Icon::Sparkles => include_str!("../icons/Sparkles.svg"),
            Icon::Square => include_str!("../icons/Square.svg"),
            Icon::Stop => include_str!("../icons/Stop.svg"),
            Icon::Sunny => include_str!("../icons/Sunny.svg"),
            Icon::SwapHorizontal => include_str!("../icons/SwapHorizontal.svg"),
            Icon::Sync => include_str!("../icons/Sync.svg"),
            Icon::Text => include_str!("../icons/Text.svg"),
            Icon::Time => include_str!("../icons/Time.svg"),
            Icon::Trash => include_str!("../icons/Trash.svg"),
        }
    }
}

#[test]
fn material_icons_use_the_theme_color() {
    use nsh_core::canvas::ViewPaint;
    use std::fs;

    for entry in fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/icons")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "svg") {
            continue;
        }
        let markup = fs::read_to_string(&path).unwrap();
        let drawing = nsh_core::svg::drawing(&markup)
            .unwrap_or_else(|err| panic!("{}: {err:?}", path.display()));
        assert!(
            drawing
                .view_paints
                .iter()
                .any(|(_, paint)| *paint == ViewPaint::FillCurrentColor),
            "{} must inherit the text color",
            path.display()
        );
    }
}
