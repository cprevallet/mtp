use libmtp::Object;
use libmtp::RawDevice;
use libmtp::search_raw_devices;
use std::ffi::OsStr;
use std::path::Path;
// Only bring over files that contain the filter string.
// const FILTER_STRING: &str = "2025-10";
// const DEST_PATH: &str = "/tmp/GARMIN/";

fn get_extension_from_filename(filename: &str) -> Option<&str> {
    Path::new(filename).extension().and_then(OsStr::to_str)
}
fn main() -> libmtp::Result<()> {
    println!("🔍 Searching for MTP devices...");

    // 3. Iterate over the Storages (e.g., Internal Memory, SD Card)
    // The API implements IntoIterator for &MtpDevice
    for device in search_raw_devices()?.filter_map(RawDevice::open_uncached) {
        // println!("Found: {:?}", device);
        for storage in &device {
            // println!("Found: {:?}", storage);
            for object in storage.iter_recursive() {
                if object.is_folder() && object.name() == "Activity" {
                    if let Object::Folder(folder) = object {
                        for activity_obj in folder.iter_recursive() {
                            // println!("Found: {}", activity_obj.name());
                            if activity_obj.is_file() {
                                let result = get_extension_from_filename(activity_obj.name());
                                if result == Some("fit") || result == Some("FIT") {
                                    // if activity_obj.name().contains(FILTER_STRING) {
                                    if let Object::File(file) = activity_obj {
                                        println!(
                                            "Found: filename:{:?} size(bytes):{:?} kind:{:?} ",
                                            file.name(),
                                            file.size(),
                                            file.kind(),
                                        );
                                        // let path = format!("{}{}", DEST_PATH, file.name());
                                        // file.copy_to_host(&path)?;
                                        // println!("Copied {:?} to {:?}", file.name(), &path);
                                    }
                                    // }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    Ok(())
}
