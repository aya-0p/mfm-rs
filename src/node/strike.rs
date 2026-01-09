use crate::internal::tokenizer::*;
use crate::node::root::*;

#[derive(Default, Debug, Clone, PartialEq, Eq)]
#[allow(unused)]
pub struct MfmStrike {
    pub children: Vec<MfmNode>,
}

impl TryFrom<MfmNode> for MfmStrike {
    type Error = ();
    fn try_from(node: MfmNode) -> Result<Self, Self::Error> {
        match node {
            MfmNode::Strike(data) => Ok(data),
            _ => Err(()),
        }
    }
}

impl Into<MfmNode> for MfmStrike {
    fn into(self) -> MfmNode {
        MfmNode::Strike(self)
    }
}

impl MfmRoot for MfmStrike {
    fn parse(data: &Vec<Token>, index: usize) -> Option<(Self, usize)>
    where
        Self: Sized,
    {
        if let Some((da, id)) = tokens_match(
            data,
            index,
            |d, i| {
                if is_type(d, i, TokenType::Tilde2) {
                    return Some(1);
                }
                None
            },
            |t| t.token_type != TokenType::Return,
            |d, i| {
                if is_type(d, i, TokenType::Tilde2) {
                    return Some(1);
                }
                None
            },
        ) {
            if da.len() == 0 {
                return None;
            }
            return Some((
                MfmStrike {
                    children: parse_max(da, |n| n.is_inline()),
                },
                id,
            ));
        } else if let Some((da, id)) = tokens_match(
            data,
            index,
            |d, i| {
                if is_type(d, i, TokenType::LStrike) {
                    return Some(1);
                }
                None
            },
            |_| true,
            |d, i| {
                if is_type(d, i, TokenType::RStrike) {
                    return Some(1);
                }
                None
            },
        ) {
            if da.len() == 0 {
                return None;
            }
            return Some((
                MfmStrike {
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
            root::{MfmNode, parse_max}, strike::MfmStrike, text::MfmText
        },
    };

    #[test]
    fn tilda() {
        let input = "~~strike~~".into();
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
            MfmStrike {
                children: vec![
                    (MfmText {
                        text: "strike".into()
                    })
                    .into()
                ]
            }
            .into()
        );
    }

    #[test]
    fn tag() {
        let input = "<s>strike</s>".into();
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
            MfmStrike {
                children: vec![
                    (MfmText {
                        text: "strike".into()
                    })
                    .into()
                ]
            }
            .into()
        );
    }

    #[test]
    fn tilda_no_close() {
        let input = "~~strike".into();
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
                text: "~~strike".into()
            }
            .into()
        );
    }

    #[test]
    fn tag_no_close() {
        let input = "<s>strike".into();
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
                text: "<s>strike".into()
            }
            .into()
        );
    }

    #[test]
    fn tilda_no_body() {
        let input: String = "~~~~".into();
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
                text: "~~~~".into()
            }
            .into()
        )
    }

    #[test]
    fn tag_no_body() {
        let input: String = "<s></s>".into();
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
                text: "<s></s>".into()
            }
            .into()
        )
    }

    #[test]
    fn tilda_return() {
        let input = "~~a\nb~~".into();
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
                text: "~~a\nb~~".into()
            }
            .into()
        );
    }
}
