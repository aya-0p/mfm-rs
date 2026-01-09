use crate::internal::tokenizer::*;
use crate::node::root::*;

#[derive(Default, Debug, Clone, PartialEq, Eq)]
#[allow(unused)]
pub struct MfmCodeBlock {
    pub code: String,
    pub lang: Option<String>,
}

impl TryFrom<MfmNode> for MfmCodeBlock {
    type Error = ();
    fn try_from(node: MfmNode) -> Result<Self, Self::Error> {
        match node {
            MfmNode::CodeBlock(data) => Ok(data),
            _ => Err(()),
        }
    }
}

impl Into<MfmNode> for MfmCodeBlock {
    fn into(self) -> MfmNode {
        MfmNode::CodeBlock(self)
    }
}

impl MfmRoot for MfmCodeBlock {
    fn parse(data: &Vec<Token>, index: usize) -> Option<(Self, usize)>
    where
        Self: Sized,
    {
        if !is_type(data, index, TokenType::CodeBlock) {
            return None;
        }
        let (middle_tokens1, _return_token, index1) = search_next_return(data, index);
        if let Some((middle_tokens2, _code_block_token, index2)) =
            search_next_token_with_return(data, index1 + 1, TokenType::CodeBlock)
        {
            let code_lang = tokens2string(to_real_tokens(middle_tokens1))
                .trim()
                .to_string();
            let code_body = tokens2string(to_real_tokens(middle_tokens2));
            return Some((
                MfmCodeBlock {
                    code: code_body,
                    lang: if code_lang == "" {
                        None
                    } else {
                        Some(code_lang)
                    },
                },
                index2 + 2,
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
            code_block::MfmCodeBlock,
            root::{MfmNode, parse_max},
            text::MfmText,
        },
    };

    /** 通常 - 言語なし */
    #[test]
    fn code_no_lang() {
        let input = "```\nabc\n```".into();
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
            MfmCodeBlock {
                code: "abc".into(),
                lang: None,
            }
            .into()
        );
    }

    /** 通常 - 言語あり */
    #[test]
    fn code_with_lang1() {
        let input = "```txt\nabc\n```".into();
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
            MfmCodeBlock {
                code: "abc".into(),
                lang: Some("txt".into()),
            }
            .into()
        );
    }

    /** 通常 - 言語あり - 前後に空白あり */
    #[test]
    fn code_with_lang2() {
        let input = "``` txt \nabc\n```".into();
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
            MfmCodeBlock {
                code: "abc".into(),
                lang: Some("txt".into()),
            }
            .into()
        );
    }

    /** 内容の途中にバッククオートあり */
    #[test]
    fn code_back_quote_inside() {
        let input = "```\naaa```\n```bbb\n```".into();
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
            MfmCodeBlock {
                code: "aaa```\n```bbb".into(),
                lang: None,
            }
            .into()
        );
    }

    /** 内容がない */
    #[test]
    fn no_content() {
        let input = "```\n```".into();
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
                text: "```\n```".into(),
            }
            .into()
        );
    }

    /** 閉じられていない */
    #[test]
    fn not_closed() {
        let input = "```js\naaa".into();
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
                text: "```js\naaa".into(),
            }
            .into()
        );
    }

    /** 前が改行でない */
    #[test]
    fn illigal_head() {
        let input = "a```\na\n```".into();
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
                text: "a```\na\n```".into(),
            }
            .into()
        );
    }

    /** 後が改行でない */
    #[test]
    fn illigal_tail1() {
        let input = "```\na\n```a".into();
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
                text: "```\na\n```a".into(),
            }
            .into()
        );
    }

    /** 後の前が改行でない */
    #[test]
    fn illigal_tail2() {
        let input = "```\na\na```".into();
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
                text: "```\na\na```".into(),
            }
            .into()
        );
    }
}
