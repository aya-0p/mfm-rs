use crate::internal::tokenizer::*;
use crate::node::root::*;

#[derive(Default, Debug, Clone, PartialEq, Eq)]
#[allow(unused)]
pub struct MfmHashtag {
    pub hashtag: String,
}

impl TryFrom<MfmNode> for MfmHashtag {
    type Error = ();
    fn try_from(node: MfmNode) -> Result<Self, Self::Error> {
        match node {
            MfmNode::Hashtag(data) => Ok(data),
            _ => Err(()),
        }
    }
}

impl Into<MfmNode> for MfmHashtag {
    fn into(self) -> MfmNode {
        MfmNode::Hashtag(self)
    }
}

impl MfmRoot for MfmHashtag {
    fn parse(data: &Vec<Token>, index: usize) -> Option<(Self, usize)>
    where
        Self: Sized,
    {
        if let Some((da, id)) = tokens_match(
            data,
            index,
            |d, i| {
                if is_type(d, i, TokenType::Hash)
                    && !is_type_dec(d, i, 1, TokenType::HalfChars)
                    && !is_type_dec(d, i, 1, TokenType::Number)
                {
                    return Some(1);
                }
                None
            },
            |_| true,
            |d, i| {
                if is_type(d, i, TokenType::Space) || is_type(d, i, TokenType::Return) {
                    return Some(1);
                }
                None
            },
        ) {
            if da.len() == 0 {
                return None;
            }
            if da.iter().all(|d| d.token_type == TokenType::Number) {
                return None;
            }
            return Some((
                MfmHashtag {
                    hashtag: tokens2string(da),
                },
                id,
            ));
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        internal::tokenizer::tokenize_all,
        node::{
            bold::MfmBold,
            root::{MfmNode, parse_max},
            text::MfmText,
        },
    };

    #[test]
    fn astr() {
        let input = "**bold**".into();
        let tokens = tokenize_all(input);
        let nodes = parse_max(tokens, |tk| match tk {
            MfmNode::Bold(_) => true,
            _ => false,
        })
        .get(0)
        .unwrap()
        .clone();
        assert_eq!(
            nodes,
            MfmBold {
                children: vec![
                    (MfmText {
                        text: "bold".into()
                    })
                    .into()
                ]
            }
            .into()
        );
    }

    #[test]
    fn astr_no_body() {
        let input = "****".into();
        let tokens = tokenize_all(input);
        let nodes = parse_max(tokens, |tk| match tk {
            MfmNode::Bold(_) => true,
            _ => false,
        })
        .get(0)
        .unwrap()
        .clone();
        assert_eq!(
            nodes,
            MfmText {
                text: "****".into(),
            }
            .into()
        );
    }

    #[test]
    fn low() {
        let input = "__bold__".into();
        let tokens = tokenize_all(input);
        let nodes = parse_max(tokens, |tk| match tk {
            MfmNode::Bold(_) => true,
            _ => false,
        })
        .get(0)
        .unwrap()
        .clone();
        assert_eq!(
            nodes,
            MfmBold {
                children: vec![
                    (MfmText {
                        text: "bold".into()
                    })
                    .into()
                ]
            }
            .into()
        );
    }

    #[test]
    fn low_number() {
        let input = "__1234__".into();
        let tokens = tokenize_all(input);
        let nodes = parse_max(tokens, |tk| match tk {
            MfmNode::Bold(_) => true,
            _ => false,
        })
        .get(0)
        .unwrap()
        .clone();
        assert_eq!(
            nodes,
            MfmBold {
                children: vec![
                    (MfmText {
                        text: "1234".into()
                    })
                    .into()
                ]
            }
            .into()
        );
    }

    #[test]
    fn low_illigal_body() {
        let input: String = "__あいうえ__".into();
        let tokens = tokenize_all(input.clone());
        let nodes = parse_max(tokens, |tk| match tk {
            MfmNode::Bold(_) => true,
            _ => false,
        })
        .get(0)
        .unwrap()
        .clone();
        assert_eq!(
            nodes,
            MfmText {
                text: input.clone(),
            }
            .into()
        )
    }

    #[test]
    fn low_no_body() {
        let input: String = "____".into();
        let tokens = tokenize_all(input.clone());
        let nodes = parse_max(tokens, |tk| match tk {
            MfmNode::Bold(_) => true,
            _ => false,
        })
        .get(0)
        .unwrap()
        .clone();
        assert_eq!(
            nodes,
            MfmText {
                text: input.clone(),
            }
            .into()
        )
    }

    #[test]
    fn tag() {
        let input = "<b>bold</b>".into();
        let tokens = tokenize_all(input);
        let nodes = parse_max(tokens, |tk| match tk {
            MfmNode::Bold(_) => true,
            _ => false,
        })
        .get(0)
        .unwrap()
        .clone();
        assert_eq!(
            nodes,
            MfmBold {
                children: vec![
                    (MfmText {
                        text: "bold".into()
                    })
                    .into()
                ]
            }
            .into()
        );
    }

    #[test]
    fn tag_no_body() {
        let input = "<b></b>".into();
        let tokens = tokenize_all(input);
        let nodes = parse_max(tokens, |tk| match tk {
            MfmNode::Bold(_) => true,
            _ => false,
        })
        .get(0)
        .unwrap()
        .clone();
        assert_eq!(
            nodes,
            MfmText {
                text: "<b></b>".into(),
            }
            .into()
        );
    }
}
