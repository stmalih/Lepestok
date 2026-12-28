use windows::{
    core::*,
    Win32::{Storage::Packaging::Appx::*, System::Com::*, UI::Shell::SHCreateStreamOnFileEx},
};
fn main() -> Result<()> {
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED).ok().unwrap();
        let factory: IAppxFactory =
            CoCreateInstance(&AppxFactory, None, CLSCTX_INPROC_SERVER).unwrap();
        let output = SHCreateStreamOnFileEx(w!("target/Menu.msix"), 0x1012, 0, true, None).unwrap();
        let writer = factory
            .CreatePackageWriter(
                &output,
                &APPX_PACKAGE_SETTINGS {
                    hashMethod: std::mem::ManuallyDrop::new(Some(CreateUri(
                        w!("http://www.w3.org/2001/04/xmlenc#sha256"),
                        URI_CREATE_FLAGS(0),
                        0,
                    )?)),
                    ..Default::default()
                },
            )
            .unwrap();
        let image = SHCreateStreamOnFileEx(w!("target/Logo.png"), 0x40, 0, false, None).unwrap();
        writer
            .AddPayloadFile(
                w!("Logo.png"),
                w!("image/png"),
                APPX_COMPRESSION_OPTION_NONE,
                &image,
            )
            .unwrap();
        let manifest =
            SHCreateStreamOnFileEx(w!("AppxManifest.xml"), 0x40, 0, false, None).unwrap();
        writer.Close(&manifest).unwrap();
        drop(writer);
        drop(output);
        let file = SHCreateStreamOnFileEx(w!("target/Menu.msix"), 0x40, 0, false, None).unwrap();
        let reader = factory.CreatePackageReader(&file).unwrap();
        reader.GetManifest()?.GetPackageId().unwrap();
        Ok(())
    }
}
