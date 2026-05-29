fn main() {
    if cfg!(target_os = "windows") {
        let mut res = winresource::WindowsResource::new();

        res.set_icon("resources/app.ico");

        res.set("ProductName", "WinUI App");
        res.set("FileDescription", "Windows Reactor App");
        res.set("CompanyName", "Safwan");
        res.set("OriginalFilename", "winuiapp.exe");

        res.compile().expect("failed to compile Windows resources");
    }
}
