use libmtp::Object;
use libmtp::RawDevice;
use libmtp::search_raw_devices;
use std::ffi::OsStr;
use std::path::Path;

fn get_extension_from_filename(filename: &str) -> Option<&str> {
    Path::new(filename).extension().and_then(OsStr::to_str)
}

fn list_files_with_extension<'a>(foldername: &'a str, extension: &'a str) -> Option<Vec<String>> {
    let mut files: Vec<String> = Vec::new();
    for device in search_raw_devices()
        .ok()?
        .filter_map(RawDevice::open_uncached)
    {
        if device.vendor().name() == "Garmin" {
            for storage in device.iter() {
                for object in storage.iter_recursive() {
                    if object.is_folder() && object.name() == foldername {
                        if let Object::Folder(folder) = object {
                            for activity_obj in folder.iter_recursive() {
                                if activity_obj.is_file() {
                                    let result = get_extension_from_filename(activity_obj.name());
                                    if result == Some(extension)
                                        || result == Some(extension.to_uppercase().as_str())
                                    {
                                        if let Object::File(file) = activity_obj {
                                            files.push(file.name().to_string());
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if files.len() != 0 {
        return Some(files);
    }
    return None;
}

fn main() -> libmtp::Result<()> {
    println!("🔍 Searching for MTP devices...");
    let result = list_files_with_extension("Activity", "fit");
    println!("{:?}", result);
    // if Ok(result) {
    // for file in files.iter() {
    //     println!(
    //         "Found: filename:{:?} size(bytes):{:?} kind:{:?} ",
    //         file.name(),
    //         file.size(),
    //         file.kind(),
    //     );
    // }
    // }

    // let path = format!("{}{}", DEST_PATH, file.name());
    // file.copy_to_host(&path)?;
    // println!("Copied {:?} to {:?}", file.name(), &path);

    // 3. Iterate over the Storages (e.g., Internal Memory, SD Card)
    // The API implements IntoIterator for &MtpDevice
    Ok(())
}
