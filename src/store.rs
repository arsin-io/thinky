use crate::model::*;
use anyhow::{Context, Result, ensure};
use std::{
    collections::HashSet,
    fs::{self, File},
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;
use uuid::Uuid;

/// The lock belongs to the open book, including across atomic manifest replacements.
pub struct Store {
    root: PathBuf,
    _lock: File,
}

impl Store {
    pub fn open(root: PathBuf) -> Result<(Self, Book)> {
        fs::create_dir_all(root.join("assets"))?;
        let lock = File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(root.join("book.lock"))?;
        lock.try_lock()
            .context("another Thinky process has this book open")?;
        let store = Self { root, _lock: lock };
        let book: Book = match fs::read(store.root.join("workspaces.json")) {
            Ok(bytes) => serde_json::from_slice(&bytes).context("invalid workspace JSON")?,
            Err(e) if e.kind() == ErrorKind::NotFound => Book::default(),
            Err(e) => return Err(e.into()),
        };
        ensure!(
            book.version == 1,
            "unsupported Thinky manifest version {}",
            book.version
        );
        if let Some(active) = book.active {
            ensure!(
                book.workspaces.iter().any(|w| w.id == active && w.open),
                "missing active workspace"
            );
        }
        let mut ids = HashSet::new();
        for w in &book.workspaces {
            ensure!(
                ids.insert(w.id) && (0.1..=8.).contains(&w.camera.zoom),
                "invalid workspace"
            );
            for c in &w.document.connections {
                ensure!(
                    ids.insert(c.id) && c.source.object != c.target.object,
                    "invalid connection"
                );
                for a in [c.source, c.target] {
                    ensure!(
                        w.document.object(a.object).is_some() && (0.0..=1.0).contains(&a.offset),
                        "invalid connection anchor"
                    );
                }
            }
            for o in &w.document.objects {
                ensure!(
                    ids.insert(o.id)
                        && o.bounds.size.width > gpui::px(0.)
                        && o.bounds.size.height > gpui::px(0.),
                    "invalid object"
                );
                if let Content::Image { asset } = o.content {
                    ensure!(store.asset(asset).is_file(), "missing image asset {asset}");
                }
            }
        }
        Ok((store, book))
    }
    pub fn asset(&self, id: Uuid) -> PathBuf {
        self.root.join("assets").join(id.to_string())
    }
    pub fn write_image(&self, data: &[u8]) -> Result<Uuid> {
        let id = Uuid::new_v4();
        atomic_write(&self.asset(id), data)?;
        Ok(id)
    }
    pub fn save(&self, book: &Book) -> Result<()> {
        atomic_write(
            &self.root.join("workspaces.json"),
            &serde_json::to_vec(book)?,
        )
    }
}
fn atomic_write(path: &Path, data: &[u8]) -> Result<()> {
    let mut temp = NamedTempFile::new_in(path.parent().unwrap())?;
    temp.write_all(data)?;
    temp.as_file().sync_all()?;
    temp.persist(path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{px, size};
    #[test]
    fn independent_workspaces_survive_reopen() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let (store, mut book) = Store::open(temp.path().into())?;
        let first = Workspace::default();
        book.active = Some(first.id);
        book.workspaces.push(first);
        let asset = store.write_image(b"encoded asset")?;
        let object = book.current_mut().unwrap().document.insert(
            Rect::new(pos(3., 4.), size(px(120.), px(80.))),
            Content::Image { asset },
        );
        book.current_mut().unwrap().camera.origin = pos(-60., 12.);
        let second = Workspace::default();
        book.active = Some(second.id);
        book.workspaces.push(second);
        book.current_mut().unwrap().name = "Notes".into();
        store.save(&book)?;
        assert!(Store::open(temp.path().into()).is_err());
        drop(store);
        let (store, loaded) = Store::open(temp.path().into())?;
        assert_eq!(loaded.current().unwrap().name, "Notes");
        assert!(loaded.current().unwrap().document.objects.is_empty());
        assert_eq!(loaded.current().unwrap().camera.origin, pos(0., 0.));
        assert_eq!(loaded.workspaces[0].camera.origin, pos(-60., 12.));
        assert!(
            matches!(loaded.workspaces[0].document.object(object).unwrap().content,Content::Image {asset: id} if id == asset)
        );
        assert_eq!(fs::read(store.asset(asset))?, b"encoded asset");
        Ok(())
    }
    #[test]
    fn closed_workspace_keeps_content_and_camera() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let (store, mut book) = Store::open(temp.path().into())?;
        let workspace = Workspace::default();
        let id = workspace.id;
        book.workspaces.push(workspace);
        book.active = Some(id);
        book.current_mut().unwrap().document.insert(
            Rect::new(pos(-8., 5.), size(px(70.), px(40.))),
            Content::Rectangle,
        );
        book.current_mut().unwrap().camera.origin = pos(21., -9.);
        book.current_mut().unwrap().camera.zoom = 1.75;
        book.current_mut().unwrap().open = false;
        book.active = None;
        store.save(&book)?;
        drop(store);

        let (_store, loaded) = Store::open(temp.path().into())?;
        assert!(loaded.active.is_none());
        let workspace = &loaded.workspaces[0];
        assert!(!workspace.open);
        assert_eq!(workspace.document.objects.len(), 1);
        assert_eq!(workspace.camera.origin, pos(21., -9.));
        assert_eq!(workspace.camera.zoom, 1.75);
        Ok(())
    }
    #[test]
    fn corrupt_data_is_preserved() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("workspaces.json");
        fs::write(&path, b"broken").unwrap();
        assert!(Store::open(temp.path().into()).is_err());
        assert_eq!(fs::read(path).unwrap(), b"broken");
    }
}
