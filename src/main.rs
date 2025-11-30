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
                        // get a folder handle, folder
                        if let Object::Folder(folder) = object {
                            for activity_obj in folder.iter_recursive() {
                                if activity_obj.is_file() {
                                    let result = get_extension_from_filename(activity_obj.name());
                                    if result == Some(extension)
                                        || result == Some(extension.to_uppercase().as_str())
                                    {
                                        //get a file handle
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

// Copy the fit file to the destination folder.
fn copy_fit_file<'a>(foldername: &'a str, filename: &'a str) -> Option<String> {
    for device in search_raw_devices()
        .ok()?
        .filter_map(RawDevice::open_uncached)
    {
        if device.vendor().name() == "Garmin" {
            for storage in device.iter() {
                for object in storage.iter_recursive() {
                    if object.is_folder() && object.name() == foldername {
                        // get a folder handle, folder
                        if let Object::Folder(folder) = object {
                            for activity_obj in folder.iter_recursive() {
                                if activity_obj.is_file() {
                                    let result = get_extension_from_filename(activity_obj.name());
                                    if result == Some("fit") || result == Some("FIT") {
                                        //get a file handle
                                        if let Object::File(file) = activity_obj {
                                            if file.name() == filename {
                                                let path = format!("/tmp/libmtp-{}", file.name());
                                                let _ = file.copy_to_host(path);
                                                return Some("Attempted".to_string());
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
    }
    return None;
}

fn main() -> libmtp::Result<()> {
    println!("🔍 Searching for MTP devices...");
    let result = list_files_with_extension("Activity", "fit");
    println!("{:?}", result);
    let result = copy_fit_file("Activity", "2024-02-08-07-33-41.fit");
    println!("{:?}", result);
    Ok(())
}
