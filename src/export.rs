use super::*;
use std::{
    io::{self, Write},
    os::windows::ffi::{OsStrExt, OsStringExt},
    path::Path,
};
use windows_sys::Win32::{Storage::FileSystem::*, UI::Controls::Dialogs::*};

fn render(list: &[Note], include: bool) -> (String, usize) {
    let mut text = String::from("\u{feff}Лепесток — заметки\r\n");
    let mut count = 0;
    for n in list.iter().filter(|n| !n.hidden || include) {
        count += 1;
        text.push_str(&format!("\r\n──────────  Заметка {count}  ──────────\r\n"));
        if let Some(path) = &n.path {
            let name = Path::new(path)
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or(path);
            text.push_str("Привязка: ");
            text.push_str(name);
            text.push_str("\r\n");
        }
        text.push_str("\r\n");
        text.push_str(
            &n.text
                .replace("\r\n", "\n")
                .replace('\r', "\n")
                .replace('\n', "\r\n"),
        );
        text.push_str("\r\n");
    }
    (text, count)
}

fn write_file(path: &Path, text: &str, items: &[Note]) -> io::Result<()> {
    let bad = |msg: &str| io::Error::new(io::ErrorKind::InvalidInput, msg.to_string());
    let parent = path
        .parent()
        .ok_or_else(|| bad("Укажите папку для сохранения."))?;
    if !path
        .extension()
        .is_some_and(|s| s.eq_ignore_ascii_case("txt"))
    {
        return Err(bad("Выберите имя с расширением .txt."));
    }
    let target = binding::key(&path.to_string_lossy());
    if target == binding::key(&binding::index().to_string_lossy())
        || items
            .iter()
            .any(|n| n.path.as_ref().is_some_and(|p| binding::key(p) == target))
    {
        return Err(bad(
            "Выберите другое имя, чтобы не заменить привязанный файл или данные приложения.",
        ));
    }
    let tmp = parent.join(format!(
        ".lepestok-{}-{}.tmp",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    ));
    let mut file = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&tmp)?;
    let wide = |p: &Path| p.as_os_str().encode_wide().chain([0]).collect::<Vec<_>>();
    let result = (|| -> io::Result<()> {
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        drop(file);
        if unsafe {
            MoveFileExW(
                wide(&tmp).as_ptr(),
                wide(path).as_ptr(),
                MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
            )
        } == 0
        {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}
pub unsafe fn run(owner: HWND) {
    let list = notes();
    let hidden = list.iter().filter(|n| n.hidden).count();
    let title = w("Лепесток — экспорт в TXT");
    let msg = |s: &str, flags| MessageBoxW(owner, w(s).as_ptr(), title.as_ptr(), flags);
    if list.is_empty() {
        msg("Нет действующих заметок для выгрузки.", MB_ICONINFORMATION);
        return;
    }
    let include = if hidden == 0 {
        false
    } else {
        match msg(&format!("Скрытых заметок: {hidden}. Включить их в файл открытым текстом?\n\nДа — выгрузить все действующие заметки.\nНет — пропустить скрытые заметки."),MB_YESNOCANCEL|MB_DEFBUTTON2|MB_ICONQUESTION){
 IDYES=>true,IDNO=>false,_=>return
 }
    };
    let (text, count) = render(&list, include);
    if count == 0 {
        msg("Все заметки скрыты. Файл не создан.", MB_ICONINFORMATION);
        return;
    }
    let mut file = vec![0u16; 32768];
    let initial = w("Лепесток — заметки.txt");
    file[..initial.len()].copy_from_slice(&initial);
    let filter = w("Текстовый файл (*.txt)\0*.txt\0");
    let ext = w("txt");
    let mut dialog: OPENFILENAMEW = zeroed();
    dialog.lStructSize = size_of::<OPENFILENAMEW>() as _;
    dialog.hwndOwner = owner;
    dialog.lpstrTitle = title.as_ptr();
    dialog.lpstrFilter = filter.as_ptr();
    dialog.nFilterIndex = 1;
    dialog.lpstrFile = file.as_mut_ptr();
    dialog.nMaxFile = file.len() as _;
    dialog.lpstrDefExt = ext.as_ptr();
    dialog.Flags =
        OFN_EXPLORER | OFN_NOCHANGEDIR | OFN_OVERWRITEPROMPT | OFN_PATHMUSTEXIST | OFN_HIDEREADONLY;
    if GetSaveFileNameW(&mut dialog) == 0 {
        if CommDlgExtendedError() != 0 {
            msg("Не удалось открыть окно сохранения.", MB_ICONWARNING);
        }
        return;
    }
    let len = file.iter().position(|v| *v == 0).unwrap_or(file.len());
    let path = PathBuf::from(std::ffi::OsString::from_wide(&file[..len]));
    match write_file(&path, &text, &list) {
        Ok(()) => {
            msg(
                &format!(
                    "Сохранено заметок: {count} из {}.\n\n{}",
                    list.len(),
                    path.display()
                ),
                MB_ICONINFORMATION,
            );
        }
        Err(e) => {
            msg(&format!("Не удалось сохранить файл.\n{e}"), MB_ICONWARNING);
        }
    }
}
pub fn verify() {
    let items = vec![
        Note {
            text: "План на завтра 📝\nВстреча в 15:00".into(),
            ..Default::default()
        },
        Note {
            text: "Вычитать статью".into(),
            path: Some(r"C:\Проект\Черновик статьи.docx".into()),
            ..Default::default()
        },
        Note {
            text: "Проверить бюджет".into(),
            path: Some(r"D:\Сметы\Бюджет.xlsx".into()),
            external: true,
            ..Default::default()
        },
        Note {
            text: "Скрытый текст".into(),
            hidden: true,
            path: Some(r"C:\Тест\Личное.txt".into()),
            ..Default::default()
        },
    ];
    let (text, count) = render(&items, false);
    assert_eq!(count, 3);
    assert!(
        !text.contains("Личное")
            && !text.contains("Скрытый")
            && !text.contains("C:\\")
            && !text.contains("D:\\")
    );
    assert!(text.contains("Привязка: Черновик статьи.docx\r\n\r\nВычитать статью"));
    assert!(text.contains("Привязка: Бюджет.xlsx") && text.contains("📝\r\nВстреча"));
    let (all, n) = render(&items, true);
    assert_eq!(n, 4);
    assert!(all.contains("Личное.txt") && all.contains("Скрытый текст"));
    let dest = data().join("Пример выгрузки.txt");
    write_file(&dest, &all, &items).unwrap();
    write_file(&dest, &text, &items).unwrap();
    assert_eq!(fs::read_to_string(&dest).unwrap(), text);
    let bound = Note {
        path: Some(dest.to_string_lossy().to_string()),
        ..Default::default()
    };
    assert!(write_file(&dest, "invalid", &[bound]).is_err());
    assert_eq!(fs::read_to_string(&dest).unwrap(), text);
    assert_eq!(render(&items[3..], false).1, 0);
    assert_eq!(render(&[], true).1, 0);
}
