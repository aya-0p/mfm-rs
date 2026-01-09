use crate::internal::tokenizer::*;
use crate::node::root::*;
use crate::node::url::MfmUrl;

#[derive(Default, Debug, Clone, PartialEq, Eq)]
#[allow(unused)]
pub struct MfmLink {
    pub silent: bool,
    pub url: String,
    pub children: Vec<MfmNode>,
}

impl TryFrom<MfmNode> for MfmLink {
    type Error = ();
    fn try_from(node: MfmNode) -> Result<Self, Self::Error> {
        match node {
            MfmNode::Link(data) => Ok(data),
            _ => Err(()),
        }
    }
}

impl Into<MfmNode> for MfmLink {
    fn into(self) -> MfmNode {
        MfmNode::Link(self)
    }
}

impl MfmRoot for MfmLink {
    fn parse(data: &Vec<Token>, mut index: usize) -> Option<(Self, usize)>
    where
        Self: Sized,
    {
        let is_silent = is_type(data, index, TokenType::Question);
        if is_silent {
            index += 1;
        }
        if !is_type(data, index, TokenType::LB) {
            return None;
        }
        if let Some((middle_tokens1, _tk1, index1)) =
            search_next_token(data, index + 1, TokenType::RB)
            && is_type(data, index1 + 1, TokenType::LP)
            && let Some((middle_tokens2, _tk2, index2)) =
                search_next_token(data, index1 + 2, TokenType::RP)
        {
            let r = parse_max(to_real_tokens(middle_tokens2), |n| match n {
                MfmNode::Url(_) => true,
                _ => false,
            });
            if let Some(url_node) = r.get(0)
                && let Ok(url) = MfmUrl::try_from(url_node.clone())
            {
                return Some((
                    MfmLink {
                        silent: is_silent,
                        url: url.url,
                        children: parse_max(to_real_tokens(middle_tokens1), |n| n.is_inline()),
                    },
                    index2 + 1,
                ));
            }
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
