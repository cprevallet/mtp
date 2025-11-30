use libmtp::RawDevice;
use libmtp::search_raw_devices;
use std::ffi::OsStr;
use std::path::Path;

fn get_extension_from_filename(filename: &str) -> Option<&str> {
    Path::new(filename).extension().and_then(OsStr::to_str)
}
fn main() -> libmtp::Result<()> {
    println!("🔍 Searching for MTP devices...");

    // 3. Iterate over the Storages (e.g., Internal Memory, SD Card)
    // The API implements IntoIterator for &MtpDevice
    for device in search_raw_devices()?.filter_map(RawDevice::open_uncached) {
        for storage in &device {
            for object in storage.iter_recursive() {
                let result = get_extension_from_filename(object.name());
                if result == Some("fit") {
                    //println!("Found: {}", object.name());
                    if object.is_file() {
                        println!("Found: {:?}", object);
                    }
                }
            }
        }
    }
    Ok(())
}
