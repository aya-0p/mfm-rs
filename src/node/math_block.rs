use crate::internal::tokenizer::*;
use crate::node::root::*;

#[derive(Default, Debug, Clone, PartialEq, Eq)]
#[allow(unused)]
pub struct MfmMathBlock {
    pub formula: String,
}

impl TryFrom<MfmNode> for MfmMathBlock {
    type Error = ();
    fn try_from(node: MfmNode) -> Result<Self, Self::Error> {
        match node {
            MfmNode::MathBlock(data) => Ok(data),
            _ => Err(()),
        }
    }
}

impl Into<MfmNode> for MfmMathBlock {
    fn into(self) -> MfmNode {
        MfmNode::MathBlock(self)
    }
}

impl MfmRoot for MfmMathBlock {
    fn parse(data: &Vec<Token>, index: usize) -> Option<(Self, usize)>
    where
        Self: Sized,
    {
        if let Some((da, id)) = tokens_match(
            data,
            index,
            |d, i| {
                if is_type(d, i, TokenType::LMathBlock) && is_head(d, i) {
                    return Some(1);
                }
                None
            },
            |_| true,
            |d, i| {
                if is_type(d, i, TokenType::RMathBlock) && is_tail(d, i) {
                    return Some(1);
                }
                None
            },
        ) {
            if da.len() == 0 {
                return None;
            }
            return Some((
                MfmMathBlock {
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
            math_block::MfmMathBlock,
            root::{MfmNode, parse_max},
            text::MfmText,
        },
    };

    /** 一行 */
    #[test]
    fn one_line() {
        let input = "\\[a = 1\\]".into();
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
            MfmMathBlock {
                formula: "a = 1".into()
            }
            .into()
        );
    }

    /** 複数行 */
    #[test]
    fn multi_line() {
        let input = "\\[\na = 1\n\\]".into();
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
            MfmMathBlock {
                formula: "a = 1".into()
            }
            .into()
        );
    }

    /** 閉じられていない */
    #[test]
    fn not_closed() {
        let input = "\\[a = 1".into();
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
                text: "\\[a = 1".into(),
            }
            .into()
        );
    }

    /** 内容がない */
    #[test]
    fn no_content() {
        let input = "\\[\\]".into();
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
                text: "\\[\\]".into(),
            }
            .into()
        );
    }
}
