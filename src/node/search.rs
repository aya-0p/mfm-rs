use crate::internal::tokenizer::*;
use crate::node::root::*;

#[derive(Default, Debug, Clone, PartialEq, Eq)]
#[allow(unused)]
pub struct MfmSearch {
    pub query: String,
    pub content: String,
}

impl TryFrom<MfmNode> for MfmSearch {
    type Error = ();
    fn try_from(node: MfmNode) -> Result<Self, Self::Error> {
        match node {
            MfmNode::Search(data) => Ok(data),
            _ => Err(()),
        }
    }
}

impl Into<MfmNode> for MfmSearch {
    fn into(self) -> MfmNode {
        MfmNode::Search(self)
    }
}

impl MfmRoot for MfmSearch {
    fn parse(data: &Vec<Token>, index: usize) -> Option<(Self, usize)>
    where
        Self: Sized,
    {
        if !is_head(data, index) {
            return None;
        }
        let (mut middle_tokens, _found_token, next_index) = search_next_return(data, index);
        let all_search_str = tokens2string(to_real_tokens(middle_tokens.clone()));
        let middle_token_num = middle_tokens.len();
        if is_type_dec(data, middle_token_num, 1, TokenType::Search)
            && is_type_dec(data, middle_token_num, 2, TokenType::Space)
        {
            remove_index(&mut middle_tokens, middle_token_num - 1);
            remove_index(&mut middle_tokens, middle_token_num - 2);
            let query: String = tokens2string(to_real_tokens(middle_tokens));

            return Some((
                MfmSearch {
                    query: query.trim().to_string(),
                    content: all_search_str,
                },
                next_index + 1,
            ));
        } else if is_type_dec(data, middle_token_num, 1, TokenType::RB)
            && is_type(data, middle_token_num, TokenType::Search)
            && is_type(data, middle_token_num, TokenType::LB)
            && is_type(data, middle_token_num, TokenType::Space)
        {
            let all_search_str = tokens2string(to_real_tokens(middle_tokens.clone()));
            remove_index(&mut middle_tokens, middle_token_num - 1);
            remove_index(&mut middle_tokens, middle_token_num - 2);
            remove_index(&mut middle_tokens, middle_token_num - 3);
            remove_index(&mut middle_tokens, middle_token_num - 4);
            let query: String = tokens2string(to_real_tokens(middle_tokens));

            return Some((
                MfmSearch {
                    query: query.trim().to_string(),
                    content: all_search_str,
                },
                next_index + 1,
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
            search::MfmSearch,
            text::MfmText,
        },
    };

    /** 通常 - search */
    #[test]
    fn search1() {
        let input = "query search".into();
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
            MfmSearch {
                query: "query".into(),
                content: "query search".into()
            }
            .into()
        );
    }

    /** 通常 - 大文字混じり */
    #[test]
    fn search2() {
        let input = "query Search".into();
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
            MfmSearch {
                query: "query".into(),
                content: "query Search".into()
            }
            .into()
        );
    }

    /** 通常 - [search] */
    #[test]
    fn search3() {
        let input = "query [search]".into();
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
            MfmSearch {
                query: "query".into(),
                content: "query [search]".into()
            }
            .into()
        );
    }

    /** 通常 - 検索 */
    #[test]
    fn search4() {
        let input = "query 検索".into();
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
            MfmSearch {
                query: "query".into(),
                content: "query 検索".into()
            }
            .into()
        );
    }

    /** 通常 - [検索] */
    #[test]
    fn search5() {
        let input = "query [検索]".into();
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
            MfmSearch {
                query: "query".into(),
                content: "query [検索]".into()
            }
            .into()
        );
    }

    /** 検索の前にスペースがない */
    #[test]
    fn search_fail1() {
        let input = "query_search".into();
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
                text: "query_search".into(),
            }
            .into()
        );
    }

    /** 検索の後が改行でない */
    #[test]
    fn illigal_tail() {
        let input = "query search*".into();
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
                text: "query search*".into(),
            }
            .into()
        );
    }

    /** 検索内容がない */
    #[test]
    fn no_content() {
        let input = " search".into();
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
                text: "_ search".into(),
            }
            .into()
        );
    }
}
