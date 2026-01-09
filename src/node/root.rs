use crate::internal::tokenizer::*;
use crate::internal::util::*;
use crate::node::bold::MfmBold;
use crate::node::center::MfmCenter;
use crate::node::code_block::MfmCodeBlock;
use crate::node::emoji_code::MfmEmojiCode;
use crate::node::r#fn::MfmFn;
use crate::node::hashtag::MfmHashtag;
use crate::node::inline_code::MfmInlineCode;
use crate::node::italic::MfmItalic;
use crate::node::link::MfmLink;
use crate::node::math_block::MfmMathBlock;
use crate::node::math_inline::MfmMathInline;
use crate::node::mention::MfmMention;
use crate::node::plain::MfmPlain;
use crate::node::quote::MfmQuote;
use crate::node::search::MfmSearch;
use crate::node::small::MfmSmall;
use crate::node::strike::MfmStrike;
use crate::node::text::MfmText;
use crate::node::unicode_emoji::MfmUnicodeEmoji;
use crate::node::url::MfmUrl;

pub fn is_head(data: &Vec<Token>, index: usize) -> bool {
    if index <= 0 {
        return true;
    }
    if let Some(d) = data.get(index - 1) {
        d.token_type == TokenType::Return
    } else {
        false
    }
}

pub fn is_tail(data: &Vec<Token>, index: usize) -> bool {
    if let Some(d) = data.get(index + 1) {
        d.token_type == TokenType::Return
    } else {
        true
    }
}

pub fn search_next_token(
    data: &Vec<Token>,
    index: usize,
    token_type: TokenType,
) -> Option<(Vec<&Token>, &Token, usize)> {
    let mut bet_tokens: Vec<&Token> = vec![];
    let mut current_index = index;
    while let Some(next_token) = data.get(current_index) {
        if next_token.token_type == token_type {
            return Some((bet_tokens, next_token, current_index));
        } else {
            bet_tokens.push(next_token);
        }
        current_index += 1;
    }
    return None;
}

pub fn search_next_token_with_return(
    data: &Vec<Token>,
    index: usize,
    token_type: TokenType,
) -> Option<(Vec<&Token>, &Token, usize)> {
    let mut bet_tokens: Vec<&Token> = vec![];
    let mut current_index = index;
    while let Some(next_token) = data.get(current_index) {
        if next_token.token_type == token_type && is_tail(data, current_index) {
            return Some((bet_tokens, next_token, current_index));
        } else {
            bet_tokens.push(next_token);
        }
        current_index += 1;
    }
    return None;
}

pub fn search_next_return(data: &Vec<Token>, index: usize) -> (Vec<&Token>, Option<&Token>, usize) {
    let mut bet_tokens: Vec<&Token> = vec![];
    let mut current_index = index;
    while let Some(next_token) = data.get(current_index) {
        if next_token.token_type == TokenType::Return {
            return (bet_tokens, Some(next_token), current_index);
        } else {
            bet_tokens.push(next_token);
        }
        current_index += 1;
    }
    return (bet_tokens, None, current_index);
}

pub fn is_type(data: &Vec<Token>, index: usize, token_type: TokenType) -> bool {
    if let Some(d) = data.get(index)
        && d.token_type == token_type
    {
        true
    } else {
        false
    }
}

pub fn is_type_dec(data: &Vec<Token>, index: usize, sub: usize, token_type: TokenType) -> bool {
    if index < sub {
        return false;
    }
    if let Some(d) = data.get(index - sub)
        && d.token_type == token_type
    {
        true
    } else {
        false
    }
}

pub fn tokens2string(data: Vec<Token>) -> String {
    let mut s = String::new();
    for tk in data {
        s += &unicode2str(&tk.data);
    }
    s
}

pub fn remove_index<T>(data: &mut Vec<T>, index: usize) {
    data.remove(index);
}

pub fn remove_index_if<T>(data: &mut Vec<T>, index: usize, predicate: impl FnOnce(&T) -> bool) {
    if let Some(d) = data.get(index)
        && predicate(d)
    {
        data.remove(index);
    }
}

pub fn remove_index_if_tokentype(data: &mut Vec<Token>, index: usize, token_type: TokenType) {
    if let Some(d) = data.get(index)
        && d.token_type == token_type
    {
        data.remove(index);
    }
}

pub fn to_real_tokens(tokens: Vec<&Token>) -> Vec<Token> {
    let mut ret_tks: Vec<Token> = vec![];
    for tk in tokens {
        ret_tks.push(tk.clone());
    }
    ret_tks
}

pub fn get_between<T>(data: &Vec<T>, mut from: usize, to: usize) -> Vec<&T> {
    let mut r = vec![];
    while from < to
        && let Some(d) = data.get(from)
    {
        r.push(d);
        from += 1;
    }
    r
}

pub fn parse_max(data: Vec<Token>, typecheck: fn(&MfmNode) -> bool) -> Vec<MfmNode> {
    let mut nodes = vec![];
    let mut index: usize = 0;
    let mut last_text = "".to_string();
    let mut last_was_text = false;
    loop {
        if let Some((n, l)) = MfmQuote::parse(&data, index) {
            let node = n.into();
            if typecheck(&node) {
                index += l;
                if last_was_text {
                    nodes.push(
                        MfmText {
                            text: last_text.clone(),
                        }
                        .into(),
                    );
                    last_was_text = false;
                }
                nodes.push(node);
                continue;
            }
        }
        if let Some((n, l)) = MfmSearch::parse(&data, index) {
            let node = n.into();
            if typecheck(&node) {
                index += l;
                if last_was_text {
                    nodes.push(
                        MfmText {
                            text: last_text.clone(),
                        }
                        .into(),
                    );
                    last_was_text = false;
                }
                nodes.push(node);
                continue;
            }
        }
        if let Some((n, l)) = MfmCodeBlock::parse(&data, index) {
            let node = n.into();
            if typecheck(&node) {
                index += l;
                if last_was_text {
                    nodes.push(
                        MfmText {
                            text: last_text.clone(),
                        }
                        .into(),
                    );
                    last_was_text = false;
                }
                nodes.push(node);
                continue;
            }
        }
        if let Some((n, l)) = MfmMathBlock::parse(&data, index) {
            let node = n.into();
            if typecheck(&node) {
                index += l;
                if last_was_text {
                    nodes.push(
                        MfmText {
                            text: last_text.clone(),
                        }
                        .into(),
                    );
                    last_was_text = false;
                }
                nodes.push(node);
                continue;
            }
        }
        if let Some((n, l)) = MfmCenter::parse(&data, index) {
            let node = n.into();
            if typecheck(&node) {
                index += l;
                if last_was_text {
                    nodes.push(
                        MfmText {
                            text: last_text.clone(),
                        }
                        .into(),
                    );
                    last_was_text = false;
                }
                nodes.push(node);
                continue;
            }
        }
        if let Some((n, l)) = MfmBold::parse(&data, index) {
            let node = n.into();
            if typecheck(&node) {
                index += l;
                if last_was_text {
                    nodes.push(
                        MfmText {
                            text: last_text.clone(),
                        }
                        .into(),
                    );
                    last_was_text = false;
                }
                nodes.push(node);
                continue;
            }
        }
        if let Some((n, l)) = MfmSmall::parse(&data, index) {
            let node = n.into();
            if typecheck(&node) {
                index += l;
                if last_was_text {
                    nodes.push(
                        MfmText {
                            text: last_text.clone(),
                        }
                        .into(),
                    );
                    last_was_text = false;
                }
                nodes.push(node);
                continue;
            }
        }
        if let Some((n, l)) = MfmItalic::parse(&data, index) {
            let node = n.into();
            if typecheck(&node) {
                index += l;
                if last_was_text {
                    nodes.push(
                        MfmText {
                            text: last_text.clone(),
                        }
                        .into(),
                    );
                    last_was_text = false;
                }
                nodes.push(node);
                continue;
            }
        }
        if let Some((n, l)) = MfmStrike::parse(&data, index) {
            let node = n.into();
            if typecheck(&node) {
                index += l;
                if last_was_text {
                    nodes.push(
                        MfmText {
                            text: last_text.clone(),
                        }
                        .into(),
                    );
                    last_was_text = false;
                }
                nodes.push(node);
                continue;
            }
        }
        if let Some((n, l)) = MfmInlineCode::parse(&data, index) {
            let node = n.into();
            if typecheck(&node) {
                index += l;
                if last_was_text {
                    nodes.push(
                        MfmText {
                            text: last_text.clone(),
                        }
                        .into(),
                    );
                    last_was_text = false;
                }
                nodes.push(node);
                continue;
            }
        }
        if let Some((n, l)) = MfmMathInline::parse(&data, index) {
            let node = n.into();
            if typecheck(&node) {
                index += l;
                if last_was_text {
                    nodes.push(
                        MfmText {
                            text: last_text.clone(),
                        }
                        .into(),
                    );
                    last_was_text = false;
                }
                nodes.push(node);
                continue;
            }
        }
        if let Some((n, l)) = MfmMention::parse(&data, index) {
            let node = n.into();
            if typecheck(&node) {
                index += l;
                if last_was_text {
                    nodes.push(
                        MfmText {
                            text: last_text.clone(),
                        }
                        .into(),
                    );
                    last_was_text = false;
                }
                nodes.push(node);
                continue;
            }
        }
        if let Some((n, l)) = MfmHashtag::parse(&data, index) {
            let node = n.into();
            if typecheck(&node) {
                index += l;
                if last_was_text {
                    nodes.push(
                        MfmText {
                            text: last_text.clone(),
                        }
                        .into(),
                    );
                    last_was_text = false;
                }
                nodes.push(node);
                continue;
            }
        }
        if let Some((n, l)) = MfmUrl::parse(&data, index) {
            let node = n.into();
            if typecheck(&node) {
                index += l;
                if last_was_text {
                    nodes.push(
                        MfmText {
                            text: last_text.clone(),
                        }
                        .into(),
                    );
                    last_was_text = false;
                }
                nodes.push(node);
                continue;
            }
        }
        if let Some((n, l)) = MfmLink::parse(&data, index) {
            let node = n.into();
            if typecheck(&node) {
                index += l;
                if last_was_text {
                    nodes.push(
                        MfmText {
                            text: last_text.clone(),
                        }
                        .into(),
                    );
                    last_was_text = false;
                }
                nodes.push(node);
                continue;
            }
        }
        if let Some((n, l)) = MfmEmojiCode::parse(&data, index) {
            let node = n.into();
            if typecheck(&node) {
                index += l;
                if last_was_text {
                    nodes.push(
                        MfmText {
                            text: last_text.clone(),
                        }
                        .into(),
                    );
                    last_was_text = false;
                }
                nodes.push(node);
                continue;
            }
        }
        if let Some((n, l)) = MfmFn::parse(&data, index) {
            let node = n.into();
            if typecheck(&node) {
                index += l;
                if last_was_text {
                    nodes.push(
                        MfmText {
                            text: last_text.clone(),
                        }
                        .into(),
                    );
                    last_was_text = false;
                }
                nodes.push(node);
                continue;
            }
        }
        if let Some((n, l)) = MfmUnicodeEmoji::parse(&data, index) {
            let node = n.into();
            if typecheck(&node) {
                index += l;
                if last_was_text {
                    nodes.push(
                        MfmText {
                            text: last_text.clone(),
                        }
                        .into(),
                    );
                    last_was_text = false;
                }
                nodes.push(node);
                continue;
            }
        }
        if let Some((n, l)) = MfmPlain::parse(&data, index) {
            let node = n.into();
            if typecheck(&node) {
                index += l;
                if last_was_text {
                    nodes.push(
                        MfmText {
                            text: last_text.clone(),
                        }
                        .into(),
                    );
                    last_was_text = false;
                }
                nodes.push(node);
                continue;
            }
        }
        if let Some((n, l)) = MfmText::parse(&data, index) {
            let text = n.text;
            index += l;
            if last_was_text {
                last_text += &text;
            } else {
                last_text = text;
            }
            last_was_text = true;
            continue;
        }
        break;
    }

    if last_was_text {
        nodes.push(
            MfmText {
                text: last_text.clone(),
            }
            .into(),
        );
    }
    nodes
}

type CheckFn = fn(&Vec<Token>, usize) -> Option<usize>;

pub fn tokens_match(
    data: &Vec<Token>,
    mut index: usize,
    head: CheckFn,
    middle: fn(Token) -> bool,
    tail: CheckFn,
) -> Option<(Vec<Token>, usize)> {
    if let Some(start_len) = head(data, index) {
        let mut middle_tks: Vec<Token> = vec![];
        index += start_len;
        while let Some(tk) = data.get(index) {
            if let Some(tail_len) = tail(data, index) {
                for t in middle_tks.clone() {
                    if !middle(t) {
                        return None;
                    }
                }
                return Some((middle_tks, index + tail_len));
            }
            middle_tks.push(tk.clone());
            index += 1;
        }
    }
    return None;
}

pub trait MfmRoot {
    /** Token列からMfmを生成、返り値は(生成されたMfm, 次のindex) */
    fn parse(data: &Vec<Token>, index: usize) -> Option<(Self, usize)>
    where
        Self: Sized;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MfmNode {
    Quote(MfmQuote),
    Search(MfmSearch),
    CodeBlock(MfmCodeBlock),
    MathBlock(MfmMathBlock),
    Center(MfmCenter),
    UnicodeEmoji(MfmUnicodeEmoji),
    EmojiCode(MfmEmojiCode),
    Bold(MfmBold),
    Small(MfmSmall),
    Italic(MfmItalic),
    Strike(MfmStrike),
    InlineCode(MfmInlineCode),
    MathInline(MfmMathInline),
    Mention(MfmMention),
    Hashtag(MfmHashtag),
    Url(MfmUrl),
    Link(MfmLink),
    Fn(MfmFn),
    Plain(MfmPlain),
    Text(MfmText),
}

impl MfmNode {
    pub fn is_simple_node(&self) -> bool {
        match self {
            Self::UnicodeEmoji(_) => true,
            Self::EmojiCode(_) => true,
            Self::Plain(_) => true,
            Self::Text(_) => true,
            _ => false,
        }
    }

    pub fn is_block(&self) -> bool {
        match self {
            Self::Quote(_) => true,
            Self::CodeBlock(_) => true,
            Self::MathBlock(_) => true,
            Self::Center(_) => true,
            Self::Search(_) => true,
            _ => false,
        }
    }

    pub fn is_inline(&self) -> bool {
        !self.is_block()
    }
}
