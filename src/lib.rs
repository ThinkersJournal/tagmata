// SPDX-License-Identifier: MIT OR Apache-2.0
//! Common building blocks for the Ant suite.
//!
//! [`Identity`] is a program's name, version and about text, taken once from its Cargo metadata.
//! [`Exit`] is the shared exit-code base, and [`exit_codes!`] declares a program's own set.
//! [`http`] makes `/about` and `/health` replies for any HTTP server.

#![deny(missing_docs)]

#[cfg(feature = "check")]
pub mod check;
pub mod http;

/// A program's name, version and about text. Build it with [`identity!`].
///
/// `Display` writes `name version`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Identity {
    name: &'static str,
    version: &'static str,
    about: &'static str,
}

impl Identity {
    /// Builds an identity from its three parts. Prefer [`identity!`], which reads them from Cargo.
    ///
    /// # Panics
    ///
    /// If any part is empty; in a `const` that is a compile error.
    pub const fn new(name: &'static str, version: &'static str, about: &'static str) -> Self {
        assert!(!name.is_empty(), "identity: the name is empty");
        assert!(!version.is_empty(), "identity: the version is empty");
        assert!(
            !about.is_empty(),
            "identity: the about text is empty; set `description` in Cargo.toml"
        );
        Self {
            name,
            version,
            about,
        }
    }

    /// The package name.
    pub const fn name(&self) -> &'static str {
        self.name
    }

    /// The package version.
    pub const fn version(&self) -> &'static str {
        self.version
    }

    /// The package description.
    pub const fn about(&self) -> &'static str {
        self.about
    }
}

impl std::fmt::Display for Identity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {}", self.name, self.version)
    }
}

/// The [`Identity`] of the package that calls it: `name`, `version` and `description` from its `Cargo.toml`.
///
/// A package with no `description` does not compile:
///
/// ```compile_fail
/// let _ = tagmata::Identity::new("name", "1.0.0", "");
/// const EMPTY: tagmata::Identity = tagmata::Identity::new("name", "1.0.0", "");
/// ```
#[macro_export]
macro_rules! identity {
    () => {
        const {
            $crate::Identity::new(
                env!("CARGO_PKG_NAME"),
                env!("CARGO_PKG_VERSION"),
                env!("CARGO_PKG_DESCRIPTION"),
            )
        }
    };
}

/// Declares an exit-code enum with `code()`, `CODES` (every variant's code) and `From` for
/// [`std::process::ExitCode`].
///
/// ```
/// tagmata::exit_codes! {
///     /// How this program ends.
///     pub enum Status { Done = 0, Failure = 1, Usage = 2, CiRed = 3 }
/// }
/// assert_eq!(Status::CiRed.code(), 3);
/// assert_eq!(Status::CODES, [0, 1, 2, 3]);
/// ```
#[macro_export]
macro_rules! exit_codes {
    (
        $(#[$meta:meta])*
        $vis:vis enum $name:ident {
            $($(#[$variant_meta:meta])* $variant:ident = $code:literal),+ $(,)?
        }
    ) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        #[repr(u8)]
        $vis enum $name {
            $($(#[$variant_meta])* $variant = $code),+
        }

        impl $name {
            /// The code of every variant, in declaration order.
            $vis const CODES: [u8; [$($code),+].len()] = [$($code),+];

            /// This variant's exit code.
            $vis const fn code(self) -> u8 {
                self as u8
            }
        }

        impl ::std::convert::From<$name> for ::std::process::ExitCode {
            fn from(status: $name) -> Self {
                Self::from(status.code())
            }
        }
    };
}

exit_codes! {
    /// The base every Ant shares. A program with more codes declares its own set with [`exit_codes!`].
    pub enum Exit {
        /// Did what was asked.
        Ok = 0,
        /// Ran, and something is not as wanted.
        Failure = 1,
        /// The command line was wrong.
        Usage = 2,
    }
}
