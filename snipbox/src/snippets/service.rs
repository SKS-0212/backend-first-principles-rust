use super::Snippet;
use super::repo::MemoryRepo;

const LANGUAGE: [&str; 4] = ["rust", "python", "javascript", "go"];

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

pub fn list(repos: &MemoryRepo) -> Vec<Snippet> {
    repos.list()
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
