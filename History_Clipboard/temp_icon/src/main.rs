use image::GenericImageView;
use std::io::Cursor;

fn main() {
    let img = image::open("../icon_source.png").unwrap();
    let (w, h) = img.dimensions();
    println!("Source: {}x{}", w, h);

    // Resize to 256x256
    let img256 = img.resize_exact(256, 256, image::imageops::FilterType::Lanczos3);
    img256.save("../src-tauri/icons/icon.png").unwrap();
    println!("icon.png (256x256) saved");

    // Generate ICO
    let rgba = img256.to_rgba8();
    let ico_img = ico::IconImage::from_rgba_data(256, 256, rgba.into_raw());
    let mut icon_dir = ico::IconDir::new(ico::ResourceType::Icon);
    icon_dir.add_entry(ico::IconDirEntry::encode(&ico_img).unwrap());
    let mut ico_bytes = Vec::new();
    icon_dir.write(&mut Cursor::new(&mut ico_bytes)).unwrap();
    std::fs::write("../src-tauri/icons/icon.ico", &ico_bytes).unwrap();
    println!("icon.ico saved");
}
