fn main() {
    // Windows: 嵌入应用程序图标到 exe 资源
    #[cfg(target_os = "windows")]
    {
        if std::path::Path::new("assets/icon.ico").exists() {
            let mut res = winres::WindowsResource::new();
            res.set_icon("assets/icon.ico");
            if let Err(e) = res.compile() {
                eprintln!("cargo:warning=无法编译 Windows 资源: {}", e);
            }
        } else {
            eprintln!("cargo:warning=assets/icon.ico 不存在，跳过图标嵌入");
        }
    }
}
