use super::repo::MemoryRepo;
use super::{Snippet, SnippetPage};

const LANGUAGE: [&str; 4] = ["rust", "python", "javascript", "go"];
const DEFAULT_LIMIT: usize = 20;
const MAX_LIMIT: usize = 100;

#[derive(Debug, PartialEq)]
pub enum SnippetError {
    UnknownLanguage,
    NotFound,
}

pub fn create(
    repo: &MemoryRepo,
    title: String,
    language: String,
    code: String,
) -> Result<Snippet, SnippetError> {
    if !LANGUAGE.contains(&language.as_str()) {
        return Err(SnippetError::UnknownLanguage);
    }
    Ok(repo.create(title, language, code))
}

pub fn get(repo: &MemoryRepo, id: u64) -> Result<Snippet, SnippetError> {
    repo.get(id).ok_or(SnippetError::NotFound)
}

pub fn list(
    repos: &MemoryRepo,
    page: Option<usize>,
    limit: Option<usize>,
    language: Option<String>,
    sort: Option<String>,
) -> SnippetPage {
    let limit: usize = match limit {
        Some(limit) => limit.clamp(1, MAX_LIMIT),
        None => DEFAULT_LIMIT,
    };

    let page: usize = match page {
        Some(page) => page.max(1),
        None => 1,
    };

    let skip: usize = (page - 1) * limit;
    let mut list: Vec<Snippet> = repos.list();

    match sort.as_deref() {
        Some("-id") => list.sort_by(|a: &Snippet, b: &Snippet| b.id.cmp(&a.id)),
        Some("title") => list.sort_by(|a: &Snippet, b: &Snippet| a.title.cmp(&b.title)),
        Some("-title") => list.sort_by(|a: &Snippet, b: &Snippet| b.title.cmp(&a.title)),
        _ => list.sort_by_key(|snippet: &Snippet| snippet.id),
    };

    let matching: Vec<Snippet> = list
        .into_iter()
        .filter(|snippet| match &language {
            Some(lang) => snippet.language == *lang,
            None => true,
        })
        .collect();

    let total: usize = matching.len();

    let data: Vec<Snippet> = matching.into_iter().skip(skip).take(limit).collect();
    SnippetPage {
        data,
        page,
        limit,
        total,
    }
}

pub fn update(
    repo: &MemoryRepo,
    id: u64,
    title: String,
    language: String,
    code: String,
) -> Result<Snippet, SnippetError> {
    if !LANGUAGE.contains(&language.as_str()) {
        return Err(SnippetError::UnknownLanguage);
    }
    repo.update(id, title, language, code)
        .ok_or(SnippetError::NotFound)
}

pub fn delete(repos: &MemoryRepo, id: u64) -> Result<(), SnippetError> {
    if repos.delete(id) {
        Ok(())
    } else {
        Err(SnippetError::NotFound)
    }
}
