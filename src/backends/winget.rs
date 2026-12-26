use super::{PackageBackend, SearchCandidate};
use anyhow::{Ok, Result, bail};
use std::future::Future;
use std::pin::Pin;

pub struct WingetBackend;

impl PackageBackend for WingetBackend {
    fn name(&self) -> &'static str {
        "winget"
    }

    fn is_available(&self) -> bool {
        false
    }

    fn search<'a>(&'a self, keyword: &'a str) -> Pin<Box<dyn Future<Output = Result<Vec<SearchCandidate>>> + Send + 'a>> {
        Box::pin(async move {
            Ok(vec![])
        })
    }

    fn is_installed<'a>(&'a self, id: &'a str, cask: bool) -> Pin<Box<dyn Future<Output = Result<bool>> + Send + 'a>> {
        Box::pin(async move {
            Ok(false)
        })
    }

    fn install<'a>(&'a self, id: &'a str, cask: bool) -> Pin<Box<dyn Future<Output = Result<()>> + Send + 'a>> {
        Box::pin(async move {
            bail!("WinGet は Windows 環境でのみ利用可能です")
        })
    }

    fn uninstall<'a>(&'a self, id: &'a str, cask: bool) -> Pin<Box<dyn Future<Output = Result<()>> + Send + 'a>> {
        Box::pin(async move {
            bail!("WinGet は Windows 環境でのみ利用可能です")
        })
    }
}
