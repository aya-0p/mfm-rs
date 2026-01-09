use crate::internal::tokenizer::*;
use crate::node::root::*;

#[derive(Default, Debug, Clone, PartialEq, Eq)]
#[allow(unused)]
pub struct MfmQuote {
    pub children: Vec<MfmNode>,
}

impl TryFrom<MfmNode> for MfmQuote {
    type Error = ();
    fn try_from(node: MfmNode) -> Result<Self, Self::Error> {
        match node {
            MfmNode::Quote(data) => Ok(data),
            _ => Err(()),
        }
    }
}

impl Into<MfmNode> for MfmQuote {
    fn into(self) -> MfmNode {
        MfmNode::Quote(self)
    }
}

impl MfmRoot for MfmQuote {
    fn parse(data: &Vec<Token>, mut index: usize) -> Option<(Self, usize)> {
        if !is_type(data, index, TokenType::GT) || !is_head(data, index) {
            return None;
        }
        let mut tokens: Vec<Token> = vec![];
        while is_type(data, index, TokenType::GT) {
            let (middle_tokens, _found_token, next_index) = search_next_return(data, index + 1);
            let mut mdle_tks = to_real_tokens(middle_tokens);
            remove_index_if_tokentype(&mut mdle_tks, 0, TokenType::Space);
            tokens.append(&mut mdle_tks);
            index = next_index + 1;
        }

        return Some((
            MfmQuote {
                children: parse_max(tokens, |_| true),
            },
            index,
        ));
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        internal::tokenizer::tokenize_all,
        node::{
            quote::MfmQuote,
            root::{MfmNode, parse_max},
            text::MfmText,
        },
    };

    /** 通常 */
    #[test]
    fn general() {
        let input = "> abc".into();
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
            MfmQuote {
                children: vec![(MfmText { text: "abc".into() }).into()]
            }
            .into()
        );
    }

    /** スペースなし */
    #[test]
    fn no_space() {
        let input = ">abc".into();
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
            MfmQuote {
                children: vec![(MfmText { text: "abc".into() }).into()]
            }
            .into()
        );
    }

    /** 複数行 */
    #[test]
    fn quote_mutli1() {
        let input = "> aaa\n> bbb".into();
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
            MfmQuote {
                children: vec![
                    MfmText {
                        text: "aaa\nbbb".into()
                    }
                    .into()
                ]
            }
            .into()
        );
    }

    /** 複数行 - 内容なき行あり */
    #[test]
    fn quote_multi2() {
        let input = "> aaa\n>".into();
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
            MfmQuote {
                children: vec![MfmText { text: "aaa".into() }.into()]
            }
            .into()
        );
    }

    /** 二重引用 */
    #[test]
    fn double_quote() {
        let input = ">> a".into();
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
            MfmQuote {
                children: vec![
                    (MfmQuote {
                        children: vec![MfmText { text: "a".into() }.into()],
                    })
                    .into()
                ]
            }
            .into()
        );
    }

    /** 直前が改行でない */
    #[test]
    fn illigal_head() {
        let input = "a> a".into();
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
                text: "a> a".into()
            }
            .into()
        );
    }

    /** 引用内容がない */
    #[test]
    fn no_content() {
        let input = ">".into();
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
                text: ">".into()
            }
            .into()
        );
    }
}
