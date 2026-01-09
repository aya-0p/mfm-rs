use crate::internal::tokenizer::*;
use crate::node::root::*;

#[derive(Default, Debug, Clone, PartialEq, Eq)]
#[allow(unused)]
pub struct MfmUrl {
    pub url: String,
    pub brackets: Option<bool>,
}

impl TryFrom<MfmNode> for MfmUrl {
    type Error = ();
    fn try_from(node: MfmNode) -> Result<Self, Self::Error> {
        match node {
            MfmNode::Url(data) => Ok(data),
            _ => Err(()),
        }
    }
}

impl Into<MfmNode> for MfmUrl {
    fn into(self) -> MfmNode {
        MfmNode::Url(self)
    }
}

impl MfmRoot for MfmUrl {
    fn parse(data: &Vec<Token>, index: usize) -> Option<(Self, usize)>
    where
        Self: Sized,
    {
        if let Some((da, id)) = tokens_match(
            data,
            index,
            |d, i| {
                if is_type(d, i, TokenType::HalfChars) && is_type(d, i, TokenType::Colon) {
                    return Some(0);
                }
                None
            },
            |_| true,
            |d, i| {
                if is_type(d, i, TokenType::RP)
                    || is_type(d, i, TokenType::Return)
                    || is_type(d, i, TokenType::Space)
                {
                    return Some(0);
                }
                None
            },
        ) {
            return Some((
                MfmUrl {
                    url: tokens2string(da),
                    brackets: Some(false),
                },
                id,
            ));
        } else if let Some((da, id)) = tokens_match(
            data,
            index,
            |d, i| {
                if is_type(d, i, TokenType::LE)
                    && is_type(d, i + 1, TokenType::HalfChars)
                    && is_type(d, i + 2, TokenType::Colon)
                {
                    return Some(1);
                }
                None
            },
            |t| t.token_type != TokenType::Return && t.token_type != TokenType::Space,
            |d, i| {
                if is_type(d, i, TokenType::GT) {
                    return Some(1);
                }
                None
            },
        ) {
            return Some((
                MfmUrl {
                    url: tokens2string(da),
                    brackets: Some(true),
                },
                id,
            ));
        }
        return None;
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
