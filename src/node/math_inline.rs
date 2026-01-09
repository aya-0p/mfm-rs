use crate::internal::tokenizer::*;
use crate::node::root::*;

#[derive(Default, Debug, Clone, PartialEq, Eq)]
#[allow(unused)]
pub struct MfmMathInline {
    pub formula: String,
}

impl TryFrom<MfmNode> for MfmMathInline {
    type Error = ();
    fn try_from(node: MfmNode) -> Result<Self, Self::Error> {
        match node {
            MfmNode::MathInline(data) => Ok(data),
            _ => Err(()),
        }
    }
}

impl Into<MfmNode> for MfmMathInline {
    fn into(self) -> MfmNode {
        MfmNode::MathInline(self)
    }
}

impl MfmRoot for MfmMathInline {
    fn parse(data: &Vec<Token>, index: usize) -> Option<(Self, usize)>
    where
        Self: Sized,
    {
        if let Some((da, id)) = tokens_match(
            data,
            index,
            |d, i| {
                if is_type(d, i, TokenType::LInlineMath) {
                    return Some(1);
                }
                None
            },
            |t| t.token_type != TokenType::Return,
            |d, i| {
                if is_type(d, i, TokenType::RInlineMath) {
                    return Some(1);
                }
                None
            },
        ) {
            if da.len() == 0 {
                return None;
            }
            return Some((
                MfmMathInline {
                    formula: tokens2string(da),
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
            math_inline::MfmMathInline,
            root::{MfmNode, parse_max},
            text::MfmText,
        },
    };

    #[test]
    fn default() {
        let input = "\\(a\\)".into();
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
            MfmMathInline {
                formula: "a".into(),
            }
            .into()
        );
    }

    #[test]
    fn no_body() {
        let input = "\\(\\)".into();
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
                text: "\\(\\)".into(),
            }
            .into()
        );
    }

    #[test]
    fn no_close() {
        let input = "\\(a".into();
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
                text: "\\(a".into()
            }
            .into()
        );
    }

    #[test]
    fn illigal_body() {
        let input = "\\(a\nb\\)".into();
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
                text: "\\(a\nb\\)".into()
            }
            .into()
        );
    }
}
