use crate::internal::tokenizer::*;
use crate::node::root::*;

#[derive(Default, Debug, Clone, PartialEq, Eq)]
#[allow(unused)]
pub struct MfmText {
    pub text: String,
}

impl TryFrom<MfmNode> for MfmText {
    type Error = ();
    fn try_from(node: MfmNode) -> Result<Self, Self::Error> {
        match node {
            MfmNode::Text(data) => Ok(data),
            _ => Err(()),
        }
    }
}

impl Into<MfmNode> for MfmText {
    fn into(self) -> MfmNode {
        MfmNode::Text(self)
    }
}

impl MfmRoot for MfmText {
    fn parse(data: &Vec<Token>, index: usize) -> Option<(Self, usize)>
    where
        Self: Sized,
    {
        if let Some(t) = data.get(index) {
            return Some((
                MfmText {
                    text: tokens2string(to_real_tokens(vec![t])),
                },
                1,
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
            text::MfmText,
        },
    };

    #[test]
    fn half_chars() {
        let input: String = "abc".into();
        let tokens = tokenize_all(input.clone());
        let nodes = parse_max(tokens, |tk| match tk {
            MfmNode::Text(_) => true,
            _ => false,
        })
        .get(0)
        .unwrap()
        .clone();
        assert_eq!(nodes, MfmText { text: input }.into());
    }

    #[test]
    fn numbers() {
        let input: String = "123".into();
        let tokens = tokenize_all(input.clone());
        let nodes = parse_max(tokens, |tk| match tk {
            MfmNode::Text(_) => true,
            _ => false,
        })
        .get(0)
        .unwrap()
        .clone();
        assert_eq!(nodes, MfmText { text: input }.into());
    }

    #[test]
    fn bold() {
        let input: String = "**bold**".into();
        let tokens = tokenize_all(input.clone());
        let nodes = parse_max(tokens, |tk| match tk {
            MfmNode::Text(_) => true,
            _ => false,
        })
        .get(0)
        .unwrap()
        .clone();
        assert_eq!(nodes, MfmText { text: input }.into());
    }

    #[test]
    fn ret() {
        let input: String = "> abc\ndef< 検索".into();
        let tokens = tokenize_all(input.clone());
        let nodes = parse_max(tokens, |tk| match tk {
            MfmNode::Text(_) => true,
            _ => false,
        })
        .get(0)
        .unwrap()
        .clone();
        assert_eq!(nodes, MfmText { text: input }.into());
    }
}
