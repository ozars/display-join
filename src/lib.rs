#![doc = include_str!("../README.md")]

use std::cell::RefCell;

/// Default separator.
pub const DEFAULT_SEPARATOR: &'static str = ", ";

/// Default trailing separator behavior.
pub const DEFAULT_TRAILING: bool = false;

/// A [std::fmt::Display] helper that renders iterator items as a joined sequence.
///
/// The separator is rendered between items. If `trailing` is enabled, the separator
/// is also rendered after the final item.
///
/// The iterator is stored in a [`RefCell`] so it can be advanced through `&self`.
/// Formatting exhausts the iterator; formatting the same value again renders nothing.
pub struct DisplayJoin<T, S> {
    iter: RefCell<T>,
    sep: S,
    trailing: bool,
}

impl<T, S> DisplayJoin<T, S> {
    /// Replaces the separator.
    pub fn separator<S2>(self, sep: S2) -> DisplayJoin<T, S2>
    where
        S2: std::fmt::Display,
    {
        DisplayJoin {
            iter: self.iter,
            sep,
            trailing: self.trailing,
        }
    }

    /// Enables a trailing separator.
    pub fn trailing(self) -> Self {
        Self {
            trailing: true,
            ..self
        }
    }
}

impl<T, S> std::fmt::Display for DisplayJoin<T, S>
where
    T: Iterator,
    T::Item: std::fmt::Display,
    S: std::fmt::Display,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.trailing {
            while let Some(item) = refcell_next(&self.iter) {
                item.fmt(f)?;
                self.sep.fmt(f)?;
            }
        } else {
            let Some(first) = refcell_next(&self.iter) else {
                return Ok(());
            };
            first.fmt(f)?;
            while let Some(item) = refcell_next(&self.iter) {
                self.sep.fmt(f)?;
                item.fmt(f)?;
            }
        }
        Ok(())
    }
}

/// Extension trait for types that can be consumed into an iterator.
pub trait IntoDisplayJoinExt
where
    Self: IntoIterator,
    Self::Item: std::fmt::Display,
{
    /// Returns a [std::fmt::Display] wrapper that renders the items with
    /// [DEFAULT_SEPARATOR] and no trailing separator.
    fn into_display_join(self) -> DisplayJoin<Self::IntoIter, &'static str>;

    /// Returns a [std::fmt::Display] wrapper that renders the items with `sep`.
    ///
    /// If `trailing` is true, a separator is also written after the last item.
    fn into_display_join_with<D>(self, sep: D, trailing: bool) -> DisplayJoin<Self::IntoIter, D>
    where
        D: std::fmt::Display;
}

impl<T> IntoDisplayJoinExt for T
where
    T: IntoIterator,
    T::Item: std::fmt::Display,
{
    fn into_display_join(self) -> DisplayJoin<Self::IntoIter, &'static str> {
        self.into_display_join_with(DEFAULT_SEPARATOR, DEFAULT_TRAILING)
    }

    fn into_display_join_with<D>(self, sep: D, trailing: bool) -> DisplayJoin<Self::IntoIter, D>
    where
        D: std::fmt::Display,
    {
        DisplayJoin {
            iter: RefCell::new(self.into_iter()),
            sep,
            trailing,
        }
    }
}

/// Extension trait for types that can be iterated by reference.
pub trait DisplayJoinExt<'a>
where
    Self: 'a,
    &'a Self: IntoIterator,
    <&'a Self as IntoIterator>::Item: std::fmt::Display,
{
    /// Returns a [std::fmt::Display] wrapper that borrows this type and renders the items
    /// with [DEFAULT_SEPARATOR] and no trailing separator.
    fn display_join(&'a self) -> DisplayJoin<<&'a Self as IntoIterator>::IntoIter, &'static str>;

    /// Returns a [std::fmt::Display] wrapper that borrows this type and renders the items
    /// with `sep`.
    ///
    /// If `trailing` is true, a separator is also written after the last item.
    fn display_join_with<D>(
        &'a self,
        sep: D,
        trailing: bool,
    ) -> DisplayJoin<<&'a Self as IntoIterator>::IntoIter, D>
    where
        D: std::fmt::Display;
}

impl<'a, T> DisplayJoinExt<'a> for T
where
    T: 'a,
    &'a T: IntoIterator,
    <&'a T as IntoIterator>::Item: std::fmt::Display,
{
    fn display_join(&'a self) -> DisplayJoin<<&'a Self as IntoIterator>::IntoIter, &'static str> {
        self.display_join_with(DEFAULT_SEPARATOR, DEFAULT_TRAILING)
    }

    fn display_join_with<D>(
        &'a self,
        sep: D,
        trailing: bool,
    ) -> DisplayJoin<<&'a Self as IntoIterator>::IntoIter, D>
    where
        D: std::fmt::Display,
    {
        DisplayJoin {
            iter: RefCell::new(self.into_iter()),
            sep,
            trailing,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_empty() {
        let v: Vec<i32> = vec![];
        assert_eq!(v.display_join().to_string(), "");
    }

    #[test]
    fn display_single() {
        assert_eq!(vec![1].display_join().to_string(), "1");
    }

    #[test]
    fn display_multiple_default_sep() {
        assert_eq!(vec![1, 2, 3].display_join().to_string(), "1, 2, 3");
    }

    #[test]
    fn display_custom_sep() {
        assert_eq!(
            vec![1, 2, 3].display_join_with(" | ", false).to_string(),
            "1 | 2 | 3"
        );
    }

    #[test]
    fn display_trailing_sep() {
        assert_eq!(
            vec![1, 2, 3].display_join_with(",", true).to_string(),
            "1,2,3,"
        );
    }

    #[test]
    fn display_empty_with_trailing_sep() {
        let v: Vec<i32> = vec![];
        assert_eq!(v.display_join_with(",", true).to_string(), "");
    }

    #[test]
    fn into_display_join_empty() {
        let v: Vec<i32> = vec![];
        assert_eq!(v.into_display_join().to_string(), "");
    }

    #[test]
    fn into_display_join_multiple() {
        assert_eq!(vec![1, 2, 3].into_display_join().to_string(), "1, 2, 3");
    }

    #[test]
    fn into_display_join_array() {
        assert_eq!([1, 2, 3].into_display_join().to_string(), "1, 2, 3");
    }

    #[test]
    fn display_strings() {
        let v = vec!["a", "b", "c"];
        assert_eq!(v.display_join().to_string(), "a, b, c");
    }

    #[test]
    fn works_with_format() {
        let v = vec![1, 2, 3];
        assert_eq!(format!("[{}]", v.display_join()), "[1, 2, 3]");
    }
}

fn refcell_next<T>(iter: &RefCell<T>) -> Option<T::Item>
where
    T: Iterator,
{
    iter.borrow_mut().next()
}

#[cfg(test)]
mod builder_tests {
    use super::*;

    #[test]
    fn builder_separator() {
        let v = vec![1, 2, 3];
        assert_eq!(v.display_join().separator(":").to_string(), "1:2:3");
    }

    #[test]
    fn builder_trailing() {
        let v = vec![1, 2, 3];
        assert_eq!(v.display_join().trailing().to_string(), "1, 2, 3, ");
    }

    #[test]
    fn builder_separator_and_trailing() {
        let v = vec![1, 2, 3];
        assert_eq!(
            v.display_join().separator("|").trailing().to_string(),
            "1|2|3|"
        );
    }

    #[test]
    fn builder_single_trailing() {
        assert_eq!(vec![1].display_join().trailing().to_string(), "1, ");
    }

    #[test]
    fn builder_empty_trailing() {
        let v: Vec<i32> = vec![];
        assert_eq!(v.display_join().separator(",").trailing().to_string(), "");
    }

    #[test]
    fn repeated_display_renders_empty() {
        let values = vec![1, 2, 3];
        let joined = values.display_join();

        assert_eq!(joined.to_string(), "1, 2, 3");
        assert_eq!(joined.to_string(), "");
    }
}
