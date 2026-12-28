use super::*;
use std::collections::{HashMap, HashSet};
#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Library {
    pub events: Vec<Event>,
    pub next: u64,
    pub color: usize,
    pub system: bool,
    pub keys: Option<[u8; 2]>,
    pub snap: bool,
    pub lines: i32,
    pub private: bool,
    pub open_start: bool,
}
#[derive(Serialize, Deserialize, Clone)]
pub struct Event {
    pub when: String,
    pub kind: String,
    pub note: Note,
}
thread_local! {pub static DB:RefCell<Library>=RefCell::default();}
#[link(name = "kernel32")]
extern "system" {
    fn GetLocalTime(t: *mut SYSTEMTIME);
}
fn stamp() -> String {
    let mut t: SYSTEMTIME = unsafe { zeroed() };
    unsafe { GetLocalTime(&mut t) };
    format!(
        "{:02}.{:02}.{}   {:02}:{:02}",
        t.wDay, t.wMonth, t.wYear, t.wHour, t.wMinute
    )
}
pub fn load() -> bool {
    let f = data().join("library.json");
    if !TEST.get() && f.exists() {
        let Some(db) = fs::read(f)
            .ok()
            .and_then(|b| serde_json::from_slice::<Library>(&b).ok())
        else {
            return false;
        };
        DB.replace(db);
    }
    true
}
pub fn id() -> u64 {
    DB.with_borrow_mut(|db| {
        db.next = db.next.max(1) + 1;
        db.next
    })
}
pub fn prepare(old: &mut [Note]) {
    let mut ids = HashSet::new();
    DB.with_borrow_mut(|db| {
        db.next = db
            .next
            .max(old.iter().map(|n| n.id).max().unwrap_or(0))
            .max(db.events.iter().map(|e| e.note.id).max().unwrap_or(0))
    });
    for n in old {
        if n.id == 0 || !ids.insert(n.id) {
            n.id = id();
            ids.insert(n.id);
        }
    }
}
pub fn blank() -> Note {
    DB.with_borrow(|db| Note {
        color: db.color % 5,
        hidden: db.private,
        ..Default::default()
    })
}
pub fn lines() -> i32 {
    DB.with_borrow(|db| match db.lines {
        1 | 5 => db.lines,
        _ => 3,
    })
}
pub fn flush() -> std::io::Result<()> {
    DB.with_borrow(|db| atomic_write(data(), "library", &serde_json::to_vec(db)?))
}
pub fn record(active: &[Note]) -> std::io::Result<()> {
    if ED.get().h != 0 {
        return Ok(());
    }
    let dirty = DB.with_borrow_mut(|db| {
        let before = db.events.len();
        let mut latest = HashMap::new();
        for (i, e) in db.events.iter().enumerate() {
            latest.insert(e.note.id, i);
        }
        for n in active {
            let kind = if let Some(&i) = latest.get(&n.id) {
                let prev = &db.events[i];
                let p = &prev.note;
                if prev.kind == "Удалена" {
                    "Восстановлена"
                } else if n.text != p.text {
                    "Изменён текст"
                } else if p.path != n.path {
                    if n.path.is_some() {
                        "Прикреплена"
                    } else {
                        "Откреплена"
                    }
                } else if p.hidden != n.hidden {
                    if n.hidden {
                        "Текст скрыт"
                    } else {
                        "Текст показан"
                    }
                } else if (p.cols, p.rows, p.width_permille, p.height_permille)
                    != (n.cols, n.rows, n.width_permille, n.height_permille)
                {
                    "Изменён размер"
                } else if p.color != n.color {
                    "Изменён цвет"
                } else if !n.external && n.path.is_none() && (p.x, p.y) != (n.x, n.y) {
                    "Перемещена"
                } else {
                    continue;
                }
            } else {
                "Создана"
            };
            db.events.push(Event {
                when: stamp(),
                kind: kind.into(),
                note: n.clone(),
            });
        }
        db.events.len() != before
    });
    if dirty {
        flush()?
    }
    Ok(())
}
pub unsafe fn trash(h: HWND) {
    let Some(n) = note(h) else { return };
    if ED.get().h != 0 {
        return;
    }
    DB.with_borrow_mut(|db| {
        db.events.push(Event {
            when: stamp(),
            kind: "Удалена".into(),
            note: n.clone(),
        })
    });
    if flush().is_err() {
        DB.with_borrow_mut(|db| db.events.pop());
        alert("Не удалось записать корзину. Заметка сохранена на столе.");
        return;
    }
    NOTES.with_borrow_mut(|v| v.retain(|a| a.h != n.h));
    if save() {
        DestroyWindow(h);
    } else {
        NOTES.with_borrow_mut(|v| v.push(n));
        DB.with_borrow_mut(|db| db.events.pop());
        let _ = flush();
    }
    launcher::redraw();
}
pub fn archived(trash: bool) -> Vec<Event> {
    let active = notes();
    let mut seen: HashMap<u64, bool> = active.iter().map(|n| (n.id, n.hidden)).collect();
    DB.with_borrow(|db| {
        let mut rows = Vec::new();
        for e in db.events.iter().rev() {
            let first = !seen.contains_key(&e.note.id);
            let masked = *seen.entry(e.note.id).or_insert(e.note.hidden);
            if trash && (!first || e.kind != "Удалена") {
                continue;
            }
            let mut row = e.clone();
            row.note.hidden |= masked;
            row.note.h = 0;
            rows.push(row);
        }
        rows
    })
}
pub unsafe fn restore(mut n: Note, copy: bool) {
    if copy {
        n.id = id();
        n.path = None;
        n.external = false;
        n.x += px(24);
        n.y += px(24);
    } else if notes().iter().any(|a| a.id == n.id) {
        return;
    }
    if !n.external && n.path.is_some() {
        if let Some(i) = desktop::icons()
            .ok()
            .and_then(|v| v.into_iter().find(|i| Some(&i.path) == n.path.as_ref()))
        {
            anchor(&mut n, &i)
        } else {
            n.external = true
        }
    }
    create(n);
    save();
    launcher::redraw();
}
pub unsafe fn verify(h: HWND) {
    let n = note(h).unwrap();
    assert_ne!(n.id, 0);
    let original = n.text.clone();
    change(h, |v| v.text = "Текст для истории".into());
    assert!(save());
    privacy::toggle(h);
    assert!(archived(false)
        .iter()
        .filter(|e| e.note.id == n.id)
        .all(|e| e.note.hidden));
    privacy::toggle(h);
    change(h, |v| v.text = original.clone());
    assert!(save());
    let mut sample = blank();
    sample.text = "Корзина".into();
    create(sample);
    save();
    let sample = notes().last().unwrap().clone();
    trash(sample.h as _);
    let item = archived(true)
        .into_iter()
        .find(|e| e.note.id == sample.id)
        .unwrap();
    restore(item.note, false);
    assert!(archived(true).is_empty());
    let restored = notes().last().unwrap().clone();
    assert_eq!(restored.text, "Корзина");
    let previous = archived(false)
        .into_iter()
        .find(|e| e.note.text == "Текст для истории")
        .unwrap();
    restore(previous.note, true);
    assert_eq!(note(h).unwrap().text, original);
    assert_eq!(notes().last().unwrap().text, "Текст для истории");
    let db: Library =
        serde_json::from_slice(&fs::read(data().join("library.json")).unwrap()).unwrap();
    assert!(db.events.len() >= 7);
    for other in notes().iter().skip(1) {
        DestroyWindow(other.h as _);
    }
    NOTES.with_borrow_mut(|v| v.truncate(1));
    save();
}
