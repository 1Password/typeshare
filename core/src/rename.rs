// Based off Serde implementation: https://github.com/serde-rs/serde/blob/7950f3cdc52d4898aa4195b853cbec12d65bb091/serde_derive/src/internals/case.rs

/// Trait to rename a string using common case or character separators.
pub trait RenameExt {
    /// Convert to camelCase.
    fn to_camel_case(&self) -> String;
    /// Convert to PascalCase.
    fn to_pascal_case(&self) -> String;
    /// Convert to snake_case.
    fn to_snake_case(&self) -> String;
    /// Convert to SCREAMING_SNAKE_CASE.
    fn to_screaming_snake_case(&self) -> String;
    /// Convert to kebab-case.
    fn to_kebab_case(&self) -> String;
    /// Convert to SCREAMING-KEBAB-CASE.
    fn to_screaming_kebab_case(&self) -> String;
}

impl RenameExt for String {
    fn to_camel_case(&self) -> String {
        let pascal = self.to_pascal_case();
        pascal[..1].to_ascii_lowercase() + &pascal[1..]
    }

    fn to_pascal_case(&self) -> String {
        let mut pascal = Self::new();
        let mut capitalize = true;
        let to_lowercase = {
            // Check if string is all uppercase, such as "URL" or "TOTP". In that case, we don't want
            // to preserve the cases.
            self.to_ascii_uppercase() == *self
        };

        for ch in self.chars() {
            if ch == '_' {
                capitalize = true;
            } else if capitalize {
                pascal.push(ch.to_ascii_uppercase());
                capitalize = false;
            } else {
                pascal.push(if to_lowercase {
                    ch.to_ascii_lowercase()
                } else {
                    ch
                });
            }
        }
        pascal
    }

    fn to_snake_case(&self) -> String {
        let mut snake = Self::new();
        let is_uppercase = self.to_ascii_uppercase() == *self;
        for (i, ch) in self.char_indices() {
            if i > 0 && ch.is_uppercase() && !is_uppercase {
                snake.push('_');
            }
            snake.push(ch.to_ascii_lowercase());
        }
        snake
    }

    fn to_screaming_snake_case(&self) -> String {
        self.to_snake_case().to_ascii_uppercase()
    }

    fn to_kebab_case(&self) -> String {
        self.to_snake_case().replace('_', "-")
    }

    fn to_screaming_kebab_case(&self) -> String {
        self.to_kebab_case().to_ascii_uppercase()
    }
}

/// Apply a serde `rename_all` rule to an enum variant name.
///
/// Mirrors `RenameRule::apply_to_variant` from serde_derive. Unlike the
/// [`RenameExt`] conversions above — which style generated identifiers and
/// deliberately normalize all-uppercase names such as `URL` — this must
/// reproduce the exact wire name serde serializes: `PDF` becomes `p_d_f`
/// under `snake_case` and `pDF` under `camelCase`.
pub(crate) fn serde_rename_variant(rename_all: &str, variant: &str) -> String {
    match rename_all {
        "lowercase" => variant.to_ascii_lowercase(),
        "UPPERCASE" => variant.to_ascii_uppercase(),
        "camelCase" => variant[..1].to_ascii_lowercase() + &variant[1..],
        "snake_case" => {
            let mut snake = String::new();
            for (i, ch) in variant.char_indices() {
                if i > 0 && ch.is_uppercase() {
                    snake.push('_');
                }
                snake.push(ch.to_ascii_lowercase());
            }
            snake
        }
        "SCREAMING_SNAKE_CASE" => serde_rename_variant("snake_case", variant).to_ascii_uppercase(),
        "kebab-case" => serde_rename_variant("snake_case", variant).replace('_', "-"),
        "SCREAMING-KEBAB-CASE" => {
            serde_rename_variant("SCREAMING_SNAKE_CASE", variant).replace('_', "-")
        }
        // "PascalCase" and unknown rules leave the name unchanged.
        _ => variant.to_owned(),
    }
}

/// Apply a serde `rename_all` rule to a struct field name.
///
/// Mirrors `RenameRule::apply_to_field` from serde_derive.
pub(crate) fn serde_rename_field(rename_all: &str, field: &str) -> String {
    match rename_all {
        "UPPERCASE" | "SCREAMING_SNAKE_CASE" => field.to_ascii_uppercase(),
        "PascalCase" => {
            let mut pascal = String::new();
            let mut capitalize = true;
            for ch in field.chars() {
                if ch == '_' {
                    capitalize = true;
                } else if capitalize {
                    pascal.push(ch.to_ascii_uppercase());
                    capitalize = false;
                } else {
                    pascal.push(ch);
                }
            }
            pascal
        }
        "camelCase" => {
            let pascal = serde_rename_field("PascalCase", field);
            pascal[..1].to_ascii_lowercase() + &pascal[1..]
        }
        "kebab-case" => field.replace('_', "-"),
        "SCREAMING-KEBAB-CASE" => {
            serde_rename_field("SCREAMING_SNAKE_CASE", field).replace('_', "-")
        }
        // "lowercase", "snake_case" and unknown rules leave the name unchanged.
        _ => field.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Test {
        original: String,
        camel_case: String,
        pascal_case: String,
        snake_case: String,
        screaming_snake_case: String,
        kebab_case: String,
        screaming_kebab_case: String,
    }

    #[test]
    fn test_rename() {
        let tests = &[
            Test {
                original: "FooBar".to_string(),
                camel_case: "fooBar".to_string(),
                pascal_case: "FooBar".to_string(),
                snake_case: "foo_bar".to_string(),
                screaming_snake_case: "FOO_BAR".to_string(),
                kebab_case: "foo-bar".to_string(),
                screaming_kebab_case: "FOO-BAR".to_string(),
            },
            Test {
                original: "foo_bar".to_string(),
                camel_case: "fooBar".to_string(),
                pascal_case: "FooBar".to_string(),
                snake_case: "foo_bar".to_string(),
                screaming_snake_case: "FOO_BAR".to_string(),
                kebab_case: "foo-bar".to_string(),
                screaming_kebab_case: "FOO-BAR".to_string(),
            },
            Test {
                original: "Hello".to_string(),
                camel_case: "hello".to_string(),
                pascal_case: "Hello".to_string(),
                snake_case: "hello".to_string(),
                screaming_snake_case: "HELLO".to_string(),
                kebab_case: "hello".to_string(),
                screaming_kebab_case: "HELLO".to_string(),
            },
            Test {
                original: "Number1".to_string(),
                camel_case: "number1".to_string(),
                pascal_case: "Number1".to_string(),
                snake_case: "number1".to_string(),
                screaming_snake_case: "NUMBER1".to_string(),
                kebab_case: "number1".to_string(),
                screaming_kebab_case: "NUMBER1".to_string(),
            },
            Test {
                original: "AddressLine1".to_string(),
                camel_case: "addressLine1".to_string(),
                pascal_case: "AddressLine1".to_string(),
                snake_case: "address_line1".to_string(),
                screaming_snake_case: "ADDRESS_LINE1".to_string(),
                kebab_case: "address-line1".to_string(),
                screaming_kebab_case: "ADDRESS-LINE1".to_string(),
            },
            Test {
                original: "URL".to_string(),
                camel_case: "url".to_string(),
                pascal_case: "Url".to_string(),
                snake_case: "url".to_string(),
                screaming_snake_case: "URL".to_string(),
                kebab_case: "url".to_string(),
                screaming_kebab_case: "URL".to_string(),
            },
        ];

        for test in tests {
            assert_eq!(test.original.to_camel_case(), test.camel_case);
            assert_eq!(test.original.to_pascal_case(), test.pascal_case);
            assert_eq!(test.original.to_snake_case(), test.snake_case);
            assert_eq!(
                test.original.to_screaming_snake_case(),
                test.screaming_snake_case
            );
            assert_eq!(test.original.to_kebab_case(), test.kebab_case);
            assert_eq!(
                test.original.to_screaming_kebab_case(),
                test.screaming_kebab_case
            );
        }
    }

    #[test]
    fn test_serde_rename_variant() {
        // (original, camelCase, PascalCase, snake_case, SCREAMING_SNAKE_CASE,
        //  kebab-case, SCREAMING-KEBAB-CASE)
        let tests = &[
            ("PDF", "pDF", "PDF", "p_d_f", "P_D_F", "p-d-f", "P-D-F"),
            ("URL", "uRL", "URL", "u_r_l", "U_R_L", "u-r-l", "U-R-L"),
            (
                "PodcastEpisode",
                "podcastEpisode",
                "PodcastEpisode",
                "podcast_episode",
                "PODCAST_EPISODE",
                "podcast-episode",
                "PODCAST-EPISODE",
            ),
            (
                "XMLParser",
                "xMLParser",
                "XMLParser",
                "x_m_l_parser",
                "X_M_L_PARSER",
                "x-m-l-parser",
                "X-M-L-PARSER",
            ),
            (
                "AddressLine1",
                "addressLine1",
                "AddressLine1",
                "address_line1",
                "ADDRESS_LINE1",
                "address-line1",
                "ADDRESS-LINE1",
            ),
            ("ABc", "aBc", "ABc", "a_bc", "A_BC", "a-bc", "A-BC"),
        ];

        for &(original, camel, pascal, snake, screaming, kebab, screaming_kebab) in tests {
            assert_eq!(serde_rename_variant("camelCase", original), camel);
            assert_eq!(serde_rename_variant("PascalCase", original), pascal);
            assert_eq!(serde_rename_variant("snake_case", original), snake);
            assert_eq!(
                serde_rename_variant("SCREAMING_SNAKE_CASE", original),
                screaming
            );
            assert_eq!(serde_rename_variant("kebab-case", original), kebab);
            assert_eq!(
                serde_rename_variant("SCREAMING-KEBAB-CASE", original),
                screaming_kebab
            );
            assert_eq!(
                serde_rename_variant("lowercase", original),
                original.to_ascii_lowercase()
            );
            assert_eq!(
                serde_rename_variant("UPPERCASE", original),
                original.to_ascii_uppercase()
            );
            // Unknown rules are a no-op.
            assert_eq!(serde_rename_variant("unknown", original), original);
        }
    }

    #[test]
    fn test_serde_rename_field() {
        // (original, camelCase, PascalCase, snake_case, SCREAMING_SNAKE_CASE,
        //  kebab-case, SCREAMING-KEBAB-CASE)
        let tests = &[
            (
                "my_field", "myField", "MyField", "my_field", "MY_FIELD", "my-field", "MY-FIELD",
            ),
            ("url", "url", "Url", "url", "URL", "url", "URL"),
            (
                "pdf_url", "pdfUrl", "PdfUrl", "pdf_url", "PDF_URL", "pdf-url", "PDF-URL",
            ),
            (
                "address_line1",
                "addressLine1",
                "AddressLine1",
                "address_line1",
                "ADDRESS_LINE1",
                "address-line1",
                "ADDRESS-LINE1",
            ),
        ];

        for &(original, camel, pascal, snake, screaming, kebab, screaming_kebab) in tests {
            assert_eq!(serde_rename_field("camelCase", original), camel);
            assert_eq!(serde_rename_field("PascalCase", original), pascal);
            assert_eq!(serde_rename_field("snake_case", original), snake);
            assert_eq!(
                serde_rename_field("SCREAMING_SNAKE_CASE", original),
                screaming
            );
            assert_eq!(serde_rename_field("kebab-case", original), kebab);
            assert_eq!(
                serde_rename_field("SCREAMING-KEBAB-CASE", original),
                screaming_kebab
            );
            // lowercase and snake_case leave field names unchanged in serde.
            assert_eq!(serde_rename_field("lowercase", original), original);
            assert_eq!(
                serde_rename_field("UPPERCASE", original),
                original.to_ascii_uppercase()
            );
            // Unknown rules are a no-op.
            assert_eq!(serde_rename_field("unknown", original), original);
        }
    }
}
