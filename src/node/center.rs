use crate::internal::tokenizer::*;
use crate::node::root::*;

#[derive(Default, Debug, Clone, PartialEq, Eq)]
#[allow(unused)]
pub struct MfmCenter {
    children: Vec<MfmNode>,
}

impl TryFrom<MfmNode> for MfmCenter {
    type Error = ();
    fn try_from(node: MfmNode) -> Result<Self, Self::Error> {
        match node {
            MfmNode::Center(data) => Ok(data),
            _ => Err(()),
        }
    }
}

impl Into<MfmNode> for MfmCenter {
    fn into(self) -> MfmNode {
        MfmNode::Center(self)
    }
}

impl MfmRoot for MfmCenter {
    fn parse(data: &Vec<Token>, index: usize) -> Option<(Self, usize)>
    where
        Self: Sized,
    {
        if let Some((da, id)) = tokens_match(
            data,
            index,
            |d, i| {
                if is_type(d, i, TokenType::RCenter) && is_head(d, i) {
                    return Some(1);
                }
                None
            },
            |_| true,
            |d, i| {
                if is_type(d, i, TokenType::LCenter) && is_tail(d, i) {
                    return Some(1);
                }
                None
            },
        ) {
            if da.len() == 0 {
                return None;
            }
            return Some((
                MfmCenter {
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
            center::MfmCenter,
            root::{MfmNode, parse_max},
            text::MfmText,
        },
    };

    /** 通常 */
    #[test]
    fn general() {
        let input = "<center>aaa</center>".into();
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
            MfmCenter {
                children: vec![(MfmText { text: "aaa".into() }).into()]
            }
            .into()
        );
    }

    /** 前が改行でない */
    #[test]
    fn illigal_head() {
        let input = "a<center>aaa</center>".into();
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
                text: "a<center>aaa</center>".into(),
            }
            .into()
        );
    }

    /** 後が改行でない */
    #[test]
    fn illigal_tail() {
        let input = "<center>aaa</center>a".into();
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
                text: "<center>aaa</center>a".into(),
            }
            .into()
        );
    }

    /** 閉じられていない */
    #[test]
    fn not_closed() {
        let input = "<center>aaa".into();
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
                text: "<center>aaa".into(),
            }
            .into()
        );
    }

    /** 内容がない */
    #[test]
    fn no_content() {
        let input = "<center></center>".into();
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
                text: "<center></center>".into(),
            }
            .into()
        );
    }
}
