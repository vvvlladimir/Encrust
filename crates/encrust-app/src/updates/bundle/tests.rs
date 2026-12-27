use super::*;

/// A bundle holding `files` under its `Contents`, alone in an emptied directory.
fn installed(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("encrust-bundle-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let bundle = dir.join("Mine.app");
    for (path, text) in files {
        let path = bundle.join(CONTENTS).join(path);
        let parent = path.parent().expect("a file under Contents has a parent");
        fs::create_dir_all(parent).expect("the temporary directory is writable");
        fs::write(path, text).expect("written");
    }
    bundle
}

/// The archive `release.yml` packs, with `files` under the bundle's `Contents`.
fn packed(files: &[(&str, &str)]) -> Vec<u8> {
    let gzip = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    let mut tar = tar::Builder::new(gzip);
    for (path, text) in files {
        let mut header = tar::Header::new_gnu();
        header.set_size(text.len() as u64);
        header.set_mode(0o755);
        header.set_cksum();
        let path = format!("{PACKED}/{CONTENTS}/{path}");
        tar.append_data(&mut header, path, text.as_bytes())
            .expect("an entry is written");
    }
    let gzip = tar.into_inner().expect("the archive closes");
    gzip.finish().expect("the gzip stream closes")
}

fn read(bundle: &Path, path: &str) -> String {
    fs::read_to_string(bundle.join(CONTENTS).join(path)).expect("the file is there")
}

#[test]
fn a_bundle_is_found_around_its_window_alone() {
    let exe = Path::new("/Applications/Encrust.app/Contents/MacOS/encrust-gui");
    assert_eq!(
        around(exe).as_deref(),
        Some(Path::new("/Applications/Encrust.app"))
    );
    assert_eq!(around(Path::new("/home/me/Encrust/encrust-gui")), None);
    assert_eq!(around(Path::new("/x/Encrust.app/a/b/encrust-gui")), None);
}

#[test]
fn everything_in_the_bundle_is_replaced_and_nothing_is_left_over() {
    let bundle = installed(
        "whole",
        &[("Info.plist", "old"), (APP, "old"), ("gone", "old")],
    );
    let archive = packed(&[
        ("Info.plist", "new"),
        (APP, "new"),
        ("Resources/icon", "new"),
    ]);

    replace(&bundle, &archive).expect("the bundle is writable");

    for path in ["Info.plist", APP, "Resources/icon"] {
        assert_eq!(read(&bundle, path), "new", "{path}");
    }
    assert!(!bundle.join(CONTENTS).join("gone").exists());
    assert!(!bundle.join(STAGING).exists());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let app = fs::metadata(bundle.join(CONTENTS).join(APP)).expect("read");
        assert_eq!(app.permissions().mode() & 0o777, 0o755, "it stays runnable");
    }
}

#[cfg(target_os = "macos")]
#[test]
fn an_updated_bundle_is_no_longer_marked_as_downloaded() {
    let marked = |bundle: &Path| {
        let listed = Command::new("/usr/bin/xattr").arg(bundle).output();
        String::from_utf8_lossy(&listed.expect("xattr runs").stdout).contains("quarantine")
    };
    let bundle = installed("marked", &[(APP, "old")]);
    let mark = ["-w", "com.apple.quarantine", "0083;00000000;Browser;"];
    let written = Command::new("/usr/bin/xattr")
        .args(mark)
        .arg(&bundle)
        .status();
    assert!(written.expect("xattr runs").success() && marked(&bundle));
    replace(&bundle, &packed(&[(APP, "new")])).expect("the bundle is writable");
    assert!(!marked(&bundle));
}

#[test]
fn an_archive_without_the_window_leaves_the_bundle_as_it_was() {
    let bundle = installed("windowless", &[(APP, "old")]);
    let replaced = replace(&bundle, &packed(&[("Info.plist", "new")]));
    assert!(matches!(replaced, Err(UpdateError::Missing(name)) if name == APP));
    assert_eq!(read(&bundle, APP), "old");
    assert!(!bundle.join(STAGING).exists());
}

#[test]
fn bytes_that_are_no_archive_leave_the_bundle_as_it_was() {
    let bundle = installed("garbage", &[(APP, "old")]);
    let replaced = replace(&bundle, b"not gzip");
    assert!(matches!(replaced, Err(UpdateError::Archive(_))));
    assert_eq!(read(&bundle, APP), "old");
}

#[test]
fn a_bundle_that_is_not_there_says_where() {
    let bundle = Path::new("/nonexistent/Encrust.app");
    let replaced = replace(bundle, &packed(&[(APP, "new")]));
    assert!(matches!(replaced, Err(UpdateError::Replace { path, .. }) if path.starts_with(bundle)));
}

#[cfg(target_os = "macos")]
#[test]
fn the_version_is_the_one_the_info_plist_states() {
    let plist = "<?xml version=\"1.0\"?><plist version=\"1.0\"><dict>\
                 <key>CFBundleShortVersionString</key><string>0.2.0</string></dict></plist>";
    let bundle = installed("version", &[("Info.plist", plist)]);
    assert_eq!(version(&bundle), Version::parse("0.2.0").ok());
    assert_eq!(version(Path::new("/nonexistent/Encrust.app")), None);
}

#[cfg(target_os = "macos")]
fn hdiutil(args: &[&str], path: &Path) {
    let done = Command::new("/usr/bin/hdiutil")
        .args(args)
        .arg(path)
        .status();
    assert!(done.is_ok_and(|status| status.success()), "{args:?}");
}

#[cfg(target_os = "macos")]
#[test]
fn a_bundle_opened_from_a_disk_image_is_on_a_read_only_volume() {
    let bundle = installed("volume", &[(APP, "window")]);
    let folder = bundle.parent().expect("it lies in a folder");
    let (image, mount) = (folder.join("Mine.dmg"), folder.join("mount"));
    let at = mount.to_str().expect("a plain path");

    let made = image.to_str().expect("a plain path");
    hdiutil(&["makehybrid", "-quiet", "-hfs", "-o", made], &bundle);
    let attach = [
        "attach",
        "-quiet",
        "-nobrowse",
        "-readonly",
        "-mountpoint",
        at,
    ];
    hdiutil(&attach, &image);
    let mounted = is_read_only(&mount);
    hdiutil(&["detach", "-quiet", "-force"], &mount);

    assert!(mounted);
    assert!(!is_read_only(&bundle));
    let _ = fs::remove_dir_all(folder);
}
