use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};
pub(super) type Key = Vec<usize>;
pub(super) type Tree = Vec<Entry>;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub(super) struct Entry {
    pub(super) name: String,
    pub(super) target: Target,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub(super) enum Target {
    Link(PathBuf),
    Group(Tree),
}

impl Entry {
    pub(super) fn link(path: PathBuf) -> Self {
        let name = path
            .file_name()
            .unwrap_or(path.as_os_str())
            .to_string_lossy()
            .into_owned();
        Self {
            name,
            target: Target::Link(path),
        }
    }
    pub(super) fn group(name: String) -> Self {
        Self {
            name,
            target: Target::Group(vec![]),
        }
    }
}
pub(super) fn get<'a>(tree: &'a Tree, key: &[usize]) -> Option<&'a Entry> {
    let (first, rest) = key.split_first()?;
    let item = tree.get(*first)?;
    if rest.is_empty() {
        return Some(item);
    }
    match &item.target {
        Target::Group(items) => get(items, rest),
        _ => None,
    }
}
pub(super) fn list<'a>(tree: &'a mut Tree, key: &[usize]) -> Option<&'a mut Tree> {
    let Some((first, rest)) = key.split_first() else {
        return Some(tree);
    };
    match &mut tree.get_mut(*first)?.target {
        Target::Group(items) => list(items, rest),
        _ => None,
    }
}
pub(super) fn relocate(
    tree: &mut Tree,
    from: &[usize],
    mut dest: Key,
    mut index: usize,
) -> Option<()> {
    if dest.starts_with(from) {
        return None;
    }
    let (&i, parent) = from.split_last()?;
    let size = list(tree, &dest)?.len();
    index = index.min(size);
    get(tree, from)?;
    let item = list(tree, parent)?.remove(i);
    if dest == parent && i < index {
        index -= 1
    } else if dest.starts_with(parent) && dest.len() > parent.len() && dest[parent.len()] > i {
        dest[parent.len()] -= 1
    }
    list(tree, &dest)?.insert(index, item);
    Some(())
}
pub(super) fn unpack(tree: &mut Tree, key: &[usize]) -> Option<()> {
    let (&i, parent) = key.split_last()?;
    let items = list(tree, parent)?;
    let Target::Group(children) = &mut items.get_mut(i)?.target else {
        return None;
    };
    let children = std::mem::take(children);
    items.splice(i..=i, children);
    Some(())
}
fn invalid() -> io::Error {
    io::Error::other("書籤資料有誤或分類超過 24 層")
}
pub(super) fn validate(items: &Tree, depth: usize) -> io::Result<()> {
    if depth > 24 {
        return Err(invalid());
    }
    for e in items {
        if e.name.trim().is_empty() {
            return Err(invalid());
        }
        match &e.target {
            Target::Group(v) => validate(v, depth + 1)?,
            Target::Link(p) if !p.is_absolute() => return Err(invalid()),
            _ => {}
        }
    }
    Ok(())
}
fn decode(data: &[u8]) -> io::Result<Tree> {
    let tree = serde_json::from_slice(data)?;
    validate(&tree, 0)?;
    Ok(tree)
}
fn replace(path: &Path, data: &[u8]) -> io::Result<()> {
    let mut f = tempfile::NamedTempFile::new_in(path.parent().ok_or_else(invalid)?)?;
    f.write_all(data)?;
    f.as_file().sync_all()?;
    f.persist(path)?;
    Ok(())
}
pub(super) fn save(path: &Path, tree: &Tree) -> io::Result<()> {
    validate(tree, 0)?;
    let data = serde_json::to_vec_pretty(tree)?;
    if path.try_exists()? {
        let previous = fs::read(path)?;
        decode(&previous)?;
        replace(&path.with_extension("json.bak"), &previous)?;
    }
    replace(path, &data)
}
pub(super) fn load(path: &Path, initial: impl FnOnce() -> Tree) -> io::Result<Tree> {
    let backup = path.with_extension("json.bak");
    if path.try_exists()? {
        let data = fs::read(path)?;
        if let Ok(tree) = decode(&data) {
            return Ok(tree);
        }
        let valid = fs::read(&backup)?;
        let tree = decode(&valid)?;
        let mut copy = tempfile::Builder::new()
            .prefix("favorites-damaged-")
            .tempfile_in(path.parent().ok_or_else(invalid)?)?;
        copy.write_all(&data)?;
        copy.keep()?;
        replace(path, &valid)?;
        return Ok(tree);
    }
    fs::create_dir_all(path.parent().ok_or_else(invalid)?)?;
    let tree = if backup.try_exists()? {
        decode(&fs::read(backup)?)?
    } else {
        initial()
    };
    save(path, &tree)?;
    Ok(tree)
}
