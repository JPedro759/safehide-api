use std::num::{NonZeroU32};
use std::vec::IntoIter;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct PageSize(NonZeroU32);

impl PageSize {
    pub const MAX: PageSize = PageSize(NonZeroU32::new(100).unwrap());
    pub const DEFAULT: PageSize = PageSize(NonZeroU32::new(30).unwrap());

    pub fn get(self) -> u32 {
        self.0.get()
    }

    pub fn fetch_limit(self) -> u32 {
        self.get() + 1
    }
}

impl Default for PageSize {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl From<u32> for PageSize {
    fn from(n: u32) -> Self {
        PageSize(NonZeroU32::new(n).unwrap_or(NonZeroU32::MIN).min(Self::MAX.0))
    }
}

/// Um item que sabe produzir o cursor que marca a sua posição na listagem.
pub trait Cursored {
    type Cursor;
    fn cursor(&self) -> Self::Cursor;
}

/// Pedido de uma página. `C` é o tipo de cursor do recurso paginado
/// (arquivos, sessões, logs...), então o compilador impede usar o cursor de
/// uma listagem em outra.
#[derive(Debug, Clone, Copy)]
pub struct PageRequest<C> {
    size: PageSize,
    after: Option<C>,
}

impl<C> PageRequest<C> {
    pub fn new(size: impl Into<PageSize>, after: Option<C>) -> Self {
        Self { size: size.into(), after }
    }

    pub fn size(&self) -> PageSize {
        self.size
    }

    /// Continuar DEPOIS deste item. `None` = primeira página.
    pub fn after(&self) -> Option<&C> {
        self.after.as_ref()
    }
}

/// Primeira página, com o tamanho padrão.
impl<C> Default for PageRequest<C> {
    fn default() -> Self {
        Self { size: PageSize::DEFAULT, after: None }
    }
}

/// Uma página de resultados, com o cursor da próxima (se houver).
#[derive(Debug)]
pub struct Page<T, C> {
    items: Vec<T>,
    next_cursor: Option<C>,
}

impl<T, C> Page<T, C> {
    /// Monta a página a partir das linhas buscadas com `size.fetch_limit()`.
    /// Se vieram mais linhas que o tamanho da página, descarta a sobra e usa
    /// o último item mantido como cursor. Assim a regra "busca limit + 1"
    /// vive aqui, testada, e não é reimplementada em cada adaptador.
    pub fn from_overfetched(mut rows: Vec<T>, size: PageSize) -> Self
    where T: Cursored<Cursor = C> {
        let limit = size.get() as usize;
        let next_cursor = if rows.len() > limit {
            rows.truncate(limit);
            rows.last().map(Cursored::cursor)
        } else {
            None
        };
        Self { items: rows, next_cursor }
    }

    pub fn items(&self) -> &[T] {
        &self.items
    }

    pub fn next_cursor(&self) -> Option<&C> {
        self.next_cursor.as_ref()
    }

    pub fn into_items(self) -> Vec<T> {
        self.items
    }

    /// Converte os itens mantendo o cursor (ex.: entidade de domínio -> DTO).
    pub fn map<U>(self, f: impl FnMut(T) -> U) -> Page<U, C> {
        Page {
            items: self.items.into_iter().map(f).collect(),
            next_cursor: self.next_cursor,
        }
    }
}

impl<T, C> IntoIterator for Page<T, C> {
    type Item = T;
    type IntoIter = IntoIter<T>;

    fn into_iter(self) -> Self::IntoIter {
        self.items.into_iter()
    }
}