use crate::model::{Doc, Scene};
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    ops::{Deref, DerefMut},
    path::Path,
};

#[derive(Serialize, Deserialize, Default)]
pub struct Tab {
    pub name: String,
    pub doc: Doc,
    #[serde(skip)]
    pub undo: Vec<Scene>,
    #[serde(skip)]
    pub redo: Vec<Scene>,
}
#[derive(Serialize, Deserialize)]
pub struct Book {
    pub tabs: Vec<Tab>,
    pub active: usize,
    pub closed: Vec<Tab>,
    next: u64,
}
impl Deref for Book {
    type Target = Tab;
    fn deref(&self) -> &Tab {
        &self.tabs[self.active]
    }
}
impl DerefMut for Book {
    fn deref_mut(&mut self) -> &mut Tab {
        &mut self.tabs[self.active]
    }
}
impl Book {
    pub fn new(doc: Doc) -> Self {
        Self {
            tabs: vec![Tab {
                name: "Tuval 1".into(),
                doc,
                ..Default::default()
            }],
            active: 0,
            closed: vec![],
            next: 2,
        }
    }
    pub fn read(path: &Path) -> Result<Self> {
        if !path.try_exists()? {
            return Ok(Self::new(Doc::load(&path.with_file_name("tuval.json"))?));
        }
        let mut book: Self = serde_json::from_slice(&fs::read(path)?)?;
        ensure!(book.active < book.tabs.len(), "Sekme bulunamadı");
        for tab in book.tabs.iter_mut().chain(&mut book.closed) {
            tab.doc.validate()?;
        }
        Ok(book)
    }
    pub fn save(&self, path: &Path) -> Result<()> {
        fs::create_dir_all(path.parent().unwrap())?;
        let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
        fs::write(&tmp, serde_json::to_vec(self)?)?;
        fs::rename(tmp, path)?;
        Ok(())
    }
    pub fn switch(&mut self, i: usize) {
        if i < self.tabs.len() {
            let dark = self.doc.dark;
            self.active = i;
            self.doc.dark = dark;
        }
    }
    pub fn add(&mut self) {
        let name = format!("Tuval {}", self.next);
        self.next += 1;
        self.tabs.push(Tab {
            name,
            ..Default::default()
        });
        self.switch(self.tabs.len() - 1);
    }
    pub fn close(&mut self, i: usize) {
        if i >= self.tabs.len() {
            return;
        }
        let dark = self.doc.dark;
        if self.tabs.len() == 1 {
            self.add()
        }
        let mut removed = self.tabs.remove(i);
        removed.undo.clear();
        removed.redo.clear();
        self.closed.push(removed);
        if self.closed.len() > 10 {
            self.closed.remove(0);
        }
        self.active = if i < self.active {
            self.active - 1
        } else {
            self.active.min(self.tabs.len() - 1)
        };
        self.doc.dark = dark;
    }
    pub fn reopen(&mut self) {
        if let Some(tab) = self.closed.pop() {
            self.tabs.push(tab);
            self.switch(self.tabs.len() - 1)
        }
    }
    pub fn undo_redo(&mut self, redo: bool) {
        let tab = &mut **self;
        let (from, to) = if redo {
            (&mut tab.redo, &mut tab.undo)
        } else {
            (&mut tab.undo, &mut tab.redo)
        };
        if let Some(scene) = from.pop() {
            to.push(std::mem::replace(&mut tab.doc.items, scene))
        }
    }
}
