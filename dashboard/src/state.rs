use crate::{Dataset, Finding, Revision};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Language {
    #[default]
    All,
    Rust,
    JavaScript,
}

impl Language {
    fn matches(self, site: &Finding) -> bool {
        match self {
            Self::All => true,
            Self::Rust => site.path.ends_with(".rs"),
            Self::JavaScript => site.path.ends_with(".js"),
        }
    }
}

pub struct Dashboard {
    data: Dataset,
    pub categories: Box<[Box<str>]>,
    index: usize,
    selected: Option<usize>,
    filter: Option<Box<str>>,
    language: Language,
    first_write: Option<usize>,
}

impl Dashboard {
    pub fn new(data: Dataset) -> Self {
        let mut categories = data
            .sites
            .iter()
            .map(|f| f.cap.as_ref())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .map(Box::<str>::from)
            .collect::<Box<[_]>>();
        categories.sort_by_key(|name| match name.as_ref() {
            "file_write" => 0,
            "file_read" => 1,
            "env_access" => 2,
            "system_time" => 3,
            "network" => 4,
            _ => 5,
        });
        let first_write = data.history.iter().position(|r| {
            r.scan.as_ref().is_some_and(|s| {
                s.rows
                    .iter()
                    .any(|&i| data.sites[i].cap.as_ref() == "file_write")
            })
        });
        let index = first_write.unwrap_or(data.history.len() - 1);
        let mut app = Self {
            data,
            categories,
            index,
            selected: None,
            filter: None,
            language: Language::All,
            first_write,
        };
        app.select_write();
        app
    }

    pub fn analyzer(&self) -> &str {
        &self.data.analyzer
    }
    pub fn revisions(&self) -> &[Revision] {
        &self.data.history
    }
    pub fn current(&self) -> &Revision {
        &self.revisions()[self.index]
    }
    pub fn index(&self) -> usize {
        self.index
    }
    pub fn first_write(&self) -> Option<usize> {
        self.first_write
    }
    pub fn filter(&self) -> Option<&str> {
        self.filter.as_deref()
    }
    pub fn active_language(&self) -> Language {
        self.language
    }
    pub fn total(&self) -> Option<usize> {
        Some(self.current().scan.as_ref()?.rows.len())
    }
    pub fn selected(&self) -> Option<&Finding> {
        self.data.sites.get(self.selected?)
    }
    pub fn selected_id(&self) -> Option<usize> {
        self.selected
    }

    pub fn count(&self, index: usize, cap: &str) -> Option<usize> {
        let scan = self.revisions().get(index)?.scan.as_ref()?;
        Some(
            scan.rows
                .iter()
                .filter(|&&id| self.data.sites[id].cap.as_ref() == cap)
                .count(),
        )
    }

    pub fn delta(&self, cap: &str) -> Option<isize> {
        let previous = self.index.checked_sub(1)?;
        Some(self.count(self.index, cap)? as isize - self.count(previous, cap)? as isize)
    }

    fn findings(&self) -> impl Iterator<Item = (usize, &Finding)> {
        self.current()
            .scan
            .iter()
            .flat_map(|s| s.rows.iter())
            .map(|&i| (i, &self.data.sites[i]))
    }

    pub fn urls_only(&self) -> bool {
        let mut network = self
            .findings()
            .filter(|(_, f)| f.cap.as_ref() == "network")
            .peekable();
        network.peek().is_some() && network.all(|(_, f)| f.origin.as_ref() == "string_literal")
    }

    fn matching_category(&self) -> impl Iterator<Item = (usize, &Finding)> {
        self.findings()
            .filter(|(_, f)| self.filter().is_none_or(|cap| cap == f.cap.as_ref()))
    }

    /// Tab counts include the category filter, independent of the selected language.
    pub fn language_counts(&self) -> Option<[usize; 3]> {
        self.current().scan.as_ref()?;
        Some(
            [Language::All, Language::Rust, Language::JavaScript].map(|lang| {
                self.matching_category()
                    .filter(|(_, f)| lang.matches(f))
                    .count()
            }),
        )
    }

    pub fn visible(&self) -> impl Iterator<Item = (usize, &Finding)> {
        self.matching_category()
            .filter(|(_, f)| self.language.matches(f))
    }

    pub fn select(&mut self, id: usize) {
        if self.visible().any(|(i, _)| i == id) {
            self.selected = Some(id);
        }
    }

    fn preferred(&self) -> Option<usize> {
        let prior = self.selected()?;
        let mut candidates = self.visible().filter(|(_, f)| prior.same_match(f));
        let (id, _) = candidates.next()?;
        candidates.next().is_none().then_some(id)
    }

    fn refresh(&mut self) {
        self.selected = self
            .preferred()
            .or_else(|| self.visible().next().map(|(id, _)| id));
    }

    pub fn go(&mut self, index: usize) {
        if index >= self.revisions().len() {
            return;
        }
        self.index = index;
        self.refresh();
    }

    pub fn language(&mut self, value: Language) {
        self.language = value;
        self.refresh();
    }

    pub fn toggle(&mut self, cap: &str) {
        self.filter = (self.filter() != Some(cap)).then(|| Box::from(cap));
        self.refresh();
    }

    pub fn clear(&mut self) {
        self.filter = None;
        self.language(Language::All);
    }

    fn select_write(&mut self) {
        let write = self
            .visible()
            .filter(|(_, site)| site.cap.as_ref() == "file_write")
            .min_by_key(|(_, site)| !site.evidence.ends_with("fs::write"))
            .map(|(id, _)| id);
        self.selected = write.or_else(|| self.visible().next().map(|(id, _)| id));
    }

    pub fn trace(&mut self) {
        if let Some(index) = self.first_write {
            self.index = index;
            self.filter = Some("file_write".into());
            self.language = Language::All;
            self.select_write();
        }
    }
}
