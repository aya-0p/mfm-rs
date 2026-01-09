use crate::internal::tokenizer::*;
use crate::node::root::*;

#[derive(Default, Debug, Clone, PartialEq, Eq)]
#[allow(unused)]
pub struct MfmMention {
    pub username: String,
    pub host: Option<String>,
    pub acct: String,
}

impl TryFrom<MfmNode> for MfmMention {
    type Error = ();
    fn try_from(node: MfmNode) -> Result<Self, Self::Error> {
        match node {
            MfmNode::Mention(data) => Ok(data),
            _ => Err(()),
        }
    }
}

impl Into<MfmNode> for MfmMention {
    fn into(self) -> MfmNode {
        MfmNode::Mention(self)
    }
}

impl MfmRoot for MfmMention {
    fn parse(data: &Vec<Token>, index: usize) -> Option<(Self, usize)>
    where
        Self: Sized,
    {
        if !is_type(data, index, TokenType::At) {
            return None;
        }
        let mut user = vec![];
        let mut host = vec![];
        let mut i = index + 1;
        while let Some(d) = data.get(i)
            && (d.token_type == TokenType::HalfChars
                || d.token_type == TokenType::Number
                || d.token_type == TokenType::Low1
                || d.token_type == TokenType::Minus
                || d.token_type == TokenType::Dot)
        {
            user.push(d);
            i += 1;
        }
        if is_type(data, i, TokenType::At) {
            i += 1;
            while let Some(d) = data.get(i)
                && (d.token_type == TokenType::HalfChars
                    || d.token_type == TokenType::Number
                    || d.token_type == TokenType::Low1
                    || d.token_type == TokenType::Minus
                    || d.token_type == TokenType::Dot)
            {
                host.push(d);
                i += 1;
            }
        }
        let r_user = to_real_tokens(user);
        let r_host = to_real_tokens(host);
        if r_user.len() == 0
            || is_type(&r_user, 0, TokenType::Minus)
            || is_type(&r_user, r_user.len() - 1, TokenType::Dot)
        {
            return None;
        }
        let username = tokens2string(r_user);
        if r_host.len() == 0 {
            return Some((
                MfmMention {
                    username: username.clone(),
                    host: None,
                    acct: String::from("@") + &username,
                },
                i,
            ));
        } else if !is_type(&r_host, 0, TokenType::Minus)
            && !is_type(&r_host, r_host.len() - 1, TokenType::Dot)
        {
            let host = tokens2string(r_host);
            return Some((
                MfmMention {
                    username: username.clone(),
                    host: Some(host.clone()),
                    acct: String::from("@") + &username + "@" + &host,
                },
                i,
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
