use crate::internal::tokenizer::*;
use crate::node::root::*;

#[derive(Default, Debug, Clone, PartialEq, Eq)]
#[allow(unused)]
pub struct MfmSmall {
    pub children: Vec<MfmNode>,
}

impl TryFrom<MfmNode> for MfmSmall {
    type Error = ();
    fn try_from(node: MfmNode) -> Result<Self, Self::Error> {
        match node {
            MfmNode::Small(data) => Ok(data),
            _ => Err(()),
        }
    }
}

impl Into<MfmNode> for MfmSmall {
    fn into(self) -> MfmNode {
        MfmNode::Small(self)
    }
}

impl MfmRoot for MfmSmall {
    fn parse(data: &Vec<Token>, index: usize) -> Option<(Self, usize)>
    where
        Self: Sized,
    {
        if let Some((da, id)) = tokens_match(
            data,
            index,
            |d, i| {
                if is_type(d, i, TokenType::LSmall) {
                    return Some(1);
                }
                None
            },
            |_| true,
            |d, i| {
                if is_type(d, i, TokenType::RSmall) {
                    return Some(1);
                }
                None
            },
        ) {
            if da.len() == 0 {
                return None;
            }
            return Some((
                MfmSmall {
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
            root::{MfmNode, parse_max},
            small::MfmSmall,
            text::MfmText,
        },
    };

    #[test]
    fn general() {
        let input = "<small>aaa</small>".into();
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
            MfmSmall {
                children: vec![(MfmText { text: "aaa".into() }).into()]
            }
            .into()
        );
    }

    #[test]
    fn no_body() {
        let input = "<small></small>".into();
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
                text: "<small></small>".into(),
            }
            .into()
        );
    }

    #[test]
    fn not_closed() {
        let input = "<small>aaa".into();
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
            (MfmText {
                text: "<small>aaa".into()
            })
            .into()
        );
    }
}
