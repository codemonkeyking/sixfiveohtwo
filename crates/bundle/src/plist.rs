//! What macOS reads about the app.

/// Info.plist for this version.
pub fn plist(version: &str) -> String {
    let entry = |(key, value): (&str, &str)| format!("\t<key>{key}</key>\n\t{value}\n");
    let text = |value: &str| format!("<string>{value}</string>");
    let entries: String = [
        ("CFBundleDevelopmentRegion", &text("en")),
        ("CFBundleExecutable", &text("six")),
        ("CFBundleIconFile", &text("six")),
        ("CFBundleIdentifier", &text("io.github.codemonkeyking.six")),
        ("CFBundleInfoDictionaryVersion", &text("6.0")),
        ("CFBundleName", &text("six")),
        ("CFBundlePackageType", &text("APPL")),
        ("CFBundleShortVersionString", &text(version)),
        ("CFBundleVersion", &text(version)),
        (
            "LSApplicationCategoryType",
            &text("public.app-category.developer-tools"),
        ),
        ("LSMinimumSystemVersion", &text("11.0")),
        (
            "NSDocumentsFolderUsageDescription",
            &text("The files of the shell are in Documents/six."),
        ),
        ("NSHighResolutionCapable", &"<true/>".to_owned()),
    ]
    .into_iter()
    .map(|(key, value)| entry((key, value)))
    .collect();
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
         <plist version=\"1.0\">\n<dict>\n{entries}</dict>\n</plist>\n"
    )
}
