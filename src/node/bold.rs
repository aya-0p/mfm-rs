use crate::internal::tokenizer::*;
use crate::node::root::*;

#[derive(Default, Debug, Clone, PartialEq, Eq)]
#[allow(unused)]
pub struct MfmBold {
    pub children: Vec<MfmNode>,
}

impl TryFrom<MfmNode> for MfmBold {
    type Error = ();
    fn try_from(node: MfmNode) -> Result<Self, Self::Error> {
        match node {
            MfmNode::Bold(data) => Ok(data),
            _ => Err(()),
        }
    }
}

impl Into<MfmNode> for MfmBold {
    fn into(self) -> MfmNode {
        MfmNode::Bold(self)
    }
}

impl MfmRoot for MfmBold {
    fn parse(data: &Vec<Token>, index: usize) -> Option<(Self, usize)>
    where
        Self: Sized,
    {
        if let Some((da, id)) = tokens_match(
            data,
            index,
            |d, i| {
                if is_type(d, i, TokenType::Astr1) && is_type(d, i + 1, TokenType::Astr1) {
                    return Some(2);
                }
                None
            },
            |_| true,
            |d, i| {
                if is_type(d, i, TokenType::Astr1) && is_type(d, i + 1, TokenType::Astr1) {
                    return Some(2);
                }
                None
            },
        ) {
            if da.len() == 0 {
                return None;
            }
            return Some((
                MfmBold {
                    children: parse_max(da, |n| n.is_inline()),
                },
                id,
            ));
        } else if let Some((da, id)) = tokens_match(
            data,
            index,
            |d, i| {
                if is_type(d, i, TokenType::Low1) && is_type(d, i + 1, TokenType::Low1) {
                    return Some(2);
                }
                None
            },
            |t| t.token_type == TokenType::Number || t.token_type == TokenType::HalfChars,
            |d, i| {
                if is_type(d, i, TokenType::Low1) && is_type(d, i + 1, TokenType::Low1) {
                    return Some(2);
                }
                None
            },
        ) {
            if da.len() == 0 {
                return None;
            }
            return Some((
                MfmBold {
                    children: parse_max(da, |n| n.is_inline()),
                },
                id,
            ));
        } else if let Some((da, id)) = tokens_match(
            data,
            index,
            |d, i| {
                if is_type(d, i, TokenType::LBold) {
                    return Some(1);
                }
                None
            },
            |_| true,
            |d, i| {
                if is_type(d, i, TokenType::RBold) {
                    return Some(1);
                }
                None
            },
        ) {
            if da.len() == 0 {
                return None;
            }
            return Some((
                MfmBold {
                    children: parse_max(da, |n| n.is_inline()),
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
    fn astr_not_closed() {
        let input = "**aa".into();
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
                text: "**aa".into(),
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
    fn low_not_closed() {
        let input: String = "__aaa".into();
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

    #[test]
    fn tag_not_closed() {
        let input = "<b>aaa".into();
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
                text: "<b>aaa".into(),
            }
            .into()
        );
    }
}
