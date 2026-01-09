use crate::internal::tokenizer::*;
use crate::node::root::*;

#[derive(Default, Debug, Clone, PartialEq, Eq)]
#[allow(unused)]
pub struct MfmInlineCode {
    pub code: String,
}

impl TryFrom<MfmNode> for MfmInlineCode {
    type Error = ();
    fn try_from(node: MfmNode) -> Result<Self, Self::Error> {
        match node {
            MfmNode::InlineCode(data) => Ok(data),
            _ => Err(()),
        }
    }
}

impl Into<MfmNode> for MfmInlineCode {
    fn into(self) -> MfmNode {
        MfmNode::InlineCode(self)
    }
}

impl MfmRoot for MfmInlineCode {
    fn parse(data: &Vec<Token>, index: usize) -> Option<(Self, usize)>
    where
        Self: Sized,
    {
        if let Some((da, id)) = tokens_match(
            data,
            index,
            |d, i| {
                if is_type(d, i, TokenType::InlineCode) {
                    return Some(1);
                }
                None
            },
            |t| t.token_type != TokenType::Return && t.token_type != TokenType::AcuteAccent,
            |d, i| {
                if is_type(d, i, TokenType::InlineCode) {
                    return Some(1);
                }
                None
            },
        ) {
            if da.len() == 0 {
                return None;
            }
            return Some((
                MfmInlineCode {
                    code: tokens2string(da),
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
            inline_code::MfmInlineCode,
            root::{MfmNode, parse_max},
            text::MfmText,
        },
    };

    #[test]
    fn default() {
        let input = "`a`".into();
        let tokens = tokenize_all(input);
        let nodes = parse_max(tokens, |tk| match tk {
            MfmNode::Bold(_) => true,
            _ => false,
        })
        .get(0)
        .unwrap()
        .clone();
        assert_eq!(nodes, MfmInlineCode { code: "a".into() }.into());
    }

    #[test]
    fn no_body() {
        let input = "``".into();
        let tokens = tokenize_all(input);
        let nodes = parse_max(tokens, |tk| match tk {
            MfmNode::Bold(_) => true,
            _ => false,
        })
        .get(0)
        .unwrap()
        .clone();
        assert_eq!(nodes, MfmText { text: "``".into() }.into());
    }

    #[test]
    fn no_close() {
        let input = "`".into();
        let tokens = tokenize_all(input);
        let nodes = parse_max(tokens, |tk| match tk {
            MfmNode::Bold(_) => true,
            _ => false,
        })
        .get(0)
        .unwrap()
        .clone();
        assert_eq!(nodes, MfmText { text: "`".into() }.into());
    }

    #[test]
    fn illigal_body1() {
        let input = "`´`".into();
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
                text: "`´`".into()
            }
            .into()
        );
    }

    #[test]
    fn illigal_body2() {
        let input = "`a\nb`".into();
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
                text: "`a\nb`".into()
            }
            .into()
        );
    }
}
