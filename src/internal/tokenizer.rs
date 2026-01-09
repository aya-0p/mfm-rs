use std::fmt;

use crate::internal::emoji::*;
use crate::internal::util::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TokenType {
    /** " ", "　", "\t" */
    Space,
    /** "\r\n", "\n" */
    Return,
    /** /search/i, "検索" */
    Search,
    /** "[" */
    LB,
    /** "]" */
    RB,
    /** "(" */
    LP,
    /** ")" */
    RP,
    /** "```" */
    CodeBlock,
    /** "\[" */
    LMathBlock,
    /** "\]" */
    RMathBlock,
    /** "<center>" */
    LCenter,
    /** "</center>" */
    RCenter,
    /** "*" */
    Astr1,
    /** "_" */
    Low1,
    /** "<b>" */
    LBold,
    /** "</b>" */
    RBold,
    /** "<small>" */
    LSmall,
    /** "</small>" */
    RSmall,
    /** "<i>" */
    LItalic,
    /** "</i>" */
    RItalic,
    /** "~~" */
    Tilde2,
    /** "<s>" */
    LStrike,
    /** "</s>" */
    RStrike,
    /** "`" */
    InlineCode,
    /** "\(" */
    LInlineMath,
    /** "\)" */
    RInlineMath,
    /** "@" */
    At,
    /** "-" */
    Minus,
    /** "." */
    Dot,
    /** "#" */
    Hash,
    /** ":" */
    Colon,
    /** "<" */
    LE,
    /** ">" */
    GT,
    /** "?" */
    Question,
    /** "!" */
    Exclamation,
    /** "$" */
    Dollar,
    /** "$[" */
    Fn,
    /** "=" */
    Equal,
    /** "," */
    Comma,
    /** "´" */
    AcuteAccent,
    /** (絵文字1つ) */
    Emoji,
    /** /[a-z]+/i */
    HalfChars,
    /** /[0-9]+/ */
    Number,
    /** (他の文字) */
    Other,
    /** (絵文字用) */
    _200D,
    /** 未設定 */
    Undefined,
}

#[derive(Debug)]
enum State {
    /** (start) */
    START,
    /** " ", "　", "\t" */
    Space,
    /** "\r" */
    R,
    /** "\r\n", "\n" */
    Return,
    /** /s/i */
    S,
    /** /se/i */
    Se,
    /** /sea/i */
    Sea,
    /** /sear/i */
    Sear,
    /** /searc/i */
    Searc,
    /** "検" */
    Ken,
    /** /search/i */
    Search,
    /** "検索" */
    KenSaku,
    /** "[" */
    LB,
    /** "]" */
    RB,
    /** "(" */
    LP,
    /** ")" */
    RP,
    /** "`" */
    Code1,
    /** "``" */
    Code2,
    /** "```" */
    CodeBlock,
    /** "\\" */
    BackSlash,
    /** "\[" */
    LMathBlock,
    /** "\]" */
    RMathBlock,
    /** "<c" */
    LC,
    /** "<ce" */
    LCe,
    /** "<cen" */
    LCen,
    /** "<cent" */
    LCent,
    /** "<cente" */
    LCente,
    /** "<center" */
    LCenter_,
    /** "<center>" */
    LCenter,
    /** "</" */
    RClose,
    /** "</c" */
    RC,
    /** "</ce" */
    RCe,
    /** "</cen" */
    RCen,
    /** "</cent" */
    RCent,
    /** "</cente" */
    RCente,
    /** "</center" */
    RCenter_,
    /** "</center>" */
    RCenter,
    /** "*" */
    Astr1,
    /** "_" */
    Low1,
    /** "<b" */
    LBo,
    /** "<b>" */
    LBold,
    /** "</b" */
    RBo,
    /** "</b>" */
    RBold,
    /** "<s" */
    LS,
    /** "<sm" */
    LSm,
    /** "<sma" */
    LSma,
    /** "<smal" */
    LSmal,
    /** "<small" */
    LSmall_,
    /** "<small>" */
    LSmall,
    /** "</s" */
    RS,
    /** "</sm" */
    RSm,
    /** "</sma" */
    RSma,
    /** "</smal" */
    RSmal,
    /** "</small" */
    RSmall_,
    /** "</small>" */
    RSmall,
    /** "<i" */
    LIt,
    /** "<i>" */
    LItalic,
    /** "</i" */
    RIt,
    /** "</i>" */
    RItalic,
    /** "~" */
    Tilda1,
    /** "~~" */
    Tilde2,
    /** "<s>" */
    LStrike,
    /** "</s>" */
    RStrike,
    /** "\(" */
    LInlineMath,
    /** "\)" */
    RInlineMath,
    /** "@" */
    At,
    /** "-" */
    Minus,
    /** "." */
    Dot,
    /** "#" */
    Hash,
    /** ":" */
    Colon,
    /** "<" */
    LE,
    /** ">" */
    GT,
    /** "?" */
    Question,
    /** "!" */
    Exclamation,
    /** "$" */
    Dollar,
    /** "$[" */
    Fn,
    /** "=" */
    Equal,
    /** "," */
    Comma,
    /** "´" */
    AcuteAccent,
    /** (絵文字1つ) */
    Emoji,
    /** /[a-z]/i */
    HalfChars,
    /** /[0-9]/ */
    Number,
    /** (他の文字) */
    Other,
    /** HalfCHars, Number, Otherのどれか */
    Unknown,
    StateReqFE0F,
    StateReqFE0F20E3,
    StateReq20E3,
    StateReqBodyColor1,
    StateReqBodyColor2,
    State1,
    State2,
    State3,
    State4_1,
    State4_2,
    State4_3,
    State5_1,
    State5_2,
    State5_3,
    State6,
    StateFlagA,
    StateFlagB,
    StateFlagC,
    StateFlagD,
    StateFlagE,
    StateFlagF,
    StateFlagG,
    StateFlagH,
    StateFlagI,
    StateFlagJ,
    StateFlagK,
    StateFlagL,
    StateFlagM,
    StateFlagN,
    StateFlagO,
    StateFlagP,
    StateFlagQ,
    StateFlagR,
    StateFlagS,
    StateFlagT,
    StateFlagU,
    StateFlagV,
    StateFlagW,
    StateFlagX,
    StateFlagY,
    StateFlagZ,
    StateHash,
    StateHash2,
    StateAstr,
    StateAstr2,
    _200D,
}

#[derive(Clone)]
pub struct Token {
    pub token_type: TokenType,
    pub data: Vec<Unicode>,
}

impl fmt::Debug for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Token {{token_type: {:#?}, data: \"{}\"}}",
            self.token_type,
            unicode2str(&self.data)
        )
    }
}

#[derive(Debug)]
struct TToken {
    token_type: TokenType,
    state: State,
    data: Vec<Unicode>,
}

fn tokenizer(mut str: Vec<Unicode>) -> Vec<Token> {
    let mut tokens = vec![];
    let mut current_token = TToken {
        token_type: TokenType::Undefined,
        state: State::START,
        data: vec![],
    };
    str.push(0);
    let mut iter = str.iter().peekable();
    while let Some(&next_char) = iter.peek() {
        match current_token.state {
            State::START => {
                current_token.state = match next_char {
                    0x20 => State::Space,
                    0x3000 => State::Space,
                    0x9 => State::Space,
                    0xD => State::R,
                    0xA => State::Return,
                    0x3E => State::GT,
                    0x73 => State::S,
                    0x53 => State::S,
                    0x691C => State::Ken,
                    0x5B => State::LB,
                    0x5D => State::RB,
                    0x28 => State::LP,
                    0x29 => State::RP,
                    0x60 => State::Code1,
                    0x5C => State::BackSlash,
                    0x3C => State::LE,
                    0x5F => State::Low1,
                    0x7E => State::Tilda1,
                    0x40 => State::At,
                    0x2D => State::Minus,
                    0x2E => State::Dot,
                    0x3A => State::Colon,
                    0x3F => State::Question,
                    0x21 => State::Exclamation,
                    0x24 => State::Dollar,
                    0x3D => State::Equal,
                    0x2C => State::Comma,
                    0xB4 => State::AcuteAccent,
                    0x2A => State::Astr1,
                    _ => State::Unknown,
                };
                iter.next();
                current_token.data.push(*next_char);
            }
            State::Space => {
                current_token.token_type = TokenType::Space;
            }
            State::R => {
                current_token.state = if *next_char == 0xA {
                    iter.next();
                    current_token.data.push(*next_char);
                    State::Return
                } else {
                    State::Unknown
                };
            }
            State::Return => {
                current_token.token_type = TokenType::Return;
            }
            State::S => {
                current_token.state = if *next_char == 0x65 || *next_char == 0x45 {
                    iter.next();
                    current_token.data.push(*next_char);
                    State::Se
                } else {
                    State::HalfChars
                };
            }
            State::Se => {
                current_token.state = if *next_char == 0x41 || *next_char == 0x61 {
                    iter.next();
                    current_token.data.push(*next_char);
                    State::Sea
                } else {
                    State::HalfChars
                };
            }
            State::Sea => {
                current_token.state = if *next_char == 0x52 || *next_char == 0x72 {
                    iter.next();
                    current_token.data.push(*next_char);
                    State::Sear
                } else {
                    State::HalfChars
                };
            }
            State::Sear => {
                current_token.state = if *next_char == 0x43 || *next_char == 0x63 {
                    iter.next();
                    current_token.data.push(*next_char);
                    State::Searc
                } else {
                    State::HalfChars
                };
            }
            State::Searc => {
                current_token.state = if *next_char == 0x48 || *next_char == 0x68 {
                    iter.next();
                    current_token.data.push(*next_char);
                    State::Search
                } else {
                    State::HalfChars
                };
            }
            State::Search => {
                current_token.token_type = TokenType::Search;
            }
            State::Ken => {
                current_token.state = if *next_char == 0x7D22 {
                    iter.next();
                    current_token.data.push(*next_char);
                    State::KenSaku
                } else {
                    State::Unknown
                };
            }
            State::KenSaku => {
                current_token.token_type = TokenType::Search;
            }
            State::LB => {
                current_token.token_type = TokenType::LB;
            }
            State::RB => {
                current_token.token_type = TokenType::RB;
            }
            State::LP => {
                current_token.token_type = TokenType::LP;
            }
            State::RP => {
                current_token.token_type = TokenType::RP;
            }
            State::Code1 => {
                if *next_char == 0x60 {
                    current_token.state = State::Code2;
                    iter.next();
                    current_token.data.push(*next_char);
                } else {
                    current_token.token_type = TokenType::InlineCode;
                }
            }
            State::Code2 => {
                if *next_char == 0x60 {
                    current_token.state = State::CodeBlock;
                    iter.next();
                    current_token.data.push(*next_char);
                } else {
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x60],
                    });
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x60],
                    });
                    current_token.state = State::START;
                    current_token.data.clear();
                }
            }
            State::CodeBlock => {
                current_token.token_type = TokenType::CodeBlock;
            }
            State::BackSlash => {
                current_token.state = if *next_char == 0x28 {
                    iter.next();
                    current_token.data.push(*next_char);
                    State::LInlineMath
                } else if *next_char == 0x29 {
                    iter.next();
                    current_token.data.push(*next_char);
                    State::RInlineMath
                } else if *next_char == 0x5B {
                    iter.next();
                    current_token.data.push(*next_char);
                    State::LMathBlock
                } else if *next_char == 0x5D {
                    iter.next();
                    current_token.data.push(*next_char);
                    State::RMathBlock
                } else {
                    State::Unknown
                };
            }
            State::LMathBlock => {
                current_token.token_type = TokenType::LMathBlock;
            }
            State::RMathBlock => {
                current_token.token_type = TokenType::RMathBlock;
            }
            State::LC => {
                if *next_char == 0x65 {
                    current_token.data.push(*next_char);
                    iter.next();
                    current_token.state = State::LCe;
                } else {
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x3C],
                    });
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x63],
                    });
                    current_token.state = State::START;
                    current_token.data.clear();
                };
            }
            State::LCe => {
                if *next_char == 0x6E {
                    current_token.data.push(*next_char);
                    iter.next();
                    current_token.state = State::LCen;
                } else {
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x3C],
                    });
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x63, 0x65],
                    });
                    current_token.state = State::START;
                    current_token.data.clear();
                };
            }
            State::LCen => {
                if *next_char == 0x74 {
                    current_token.data.push(*next_char);
                    iter.next();
                    current_token.state = State::LCent;
                } else {
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x3C],
                    });
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x63, 0x65, 0x6E],
                    });
                    current_token.state = State::START;
                    current_token.data.clear();
                };
            }
            State::LCent => {
                if *next_char == 0x65 {
                    current_token.data.push(*next_char);
                    iter.next();
                    current_token.state = State::LCente;
                } else {
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x3C],
                    });
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x63, 0x65, 0x6E, 0x74],
                    });
                    current_token.state = State::START;
                    current_token.data.clear();
                };
            }
            State::LCente => {
                if *next_char == 0x72 {
                    current_token.data.push(*next_char);
                    iter.next();
                    current_token.state = State::LCenter_;
                } else {
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x3C],
                    });
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x63, 0x65, 0x6E, 0x74, 0x65],
                    });
                    current_token.state = State::START;
                    current_token.data.clear();
                };
            }
            State::LCenter_ => {
                if *next_char == 0x3E {
                    current_token.data.push(*next_char);
                    iter.next();
                    current_token.state = State::LCenter;
                } else {
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x3C],
                    });
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x63, 0x65, 0x6E, 0x74, 0x65, 0x72],
                    });
                    current_token.state = State::START;
                    current_token.data.clear();
                };
            }
            State::LCenter => {
                current_token.token_type = TokenType::LCenter;
            }
            State::RClose => {
                if *next_char == 0x63 {
                    current_token.data.push(*next_char);
                    iter.next();
                    current_token.state = State::RC;
                } else if *next_char == 0x62 {
                    current_token.data.push(*next_char);
                    iter.next();
                    current_token.state = State::RBo;
                } else if *next_char == 0x73 {
                    current_token.data.push(*next_char);
                    iter.next();
                    current_token.state = State::RS;
                } else if *next_char == 0x69 {
                    current_token.data.push(*next_char);
                    iter.next();
                    current_token.state = State::RIt;
                } else {
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x3C],
                    });
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x2F],
                    });
                    current_token.state = State::START;
                    current_token.data.clear();
                };
            }
            State::RC => {
                if *next_char == 0x65 {
                    current_token.data.push(*next_char);
                    iter.next();
                    current_token.state = State::RCe;
                } else {
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x3C],
                    });
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x2F],
                    });
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x63],
                    });
                    current_token.state = State::START;
                    current_token.data.clear();
                };
            }
            State::RCe => {
                if *next_char == 0x6E {
                    current_token.data.push(*next_char);
                    iter.next();
                    current_token.state = State::RCen;
                } else {
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x3C],
                    });
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x2F],
                    });
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x63, 0x65],
                    });
                    current_token.state = State::START;
                    current_token.data.clear();
                };
            }
            State::RCen => {
                if *next_char == 0x74 {
                    current_token.data.push(*next_char);
                    iter.next();
                    current_token.state = State::RCent;
                } else {
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x3C],
                    });
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x2F],
                    });
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x63, 0x65, 0x6E],
                    });
                    current_token.state = State::START;
                    current_token.data.clear();
                };
            }
            State::RCent => {
                if *next_char == 0x65 {
                    current_token.data.push(*next_char);
                    iter.next();
                    current_token.state = State::RCente;
                } else {
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x3C],
                    });
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x2F],
                    });
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x63, 0x65, 0x6E, 0x74],
                    });
                    current_token.state = State::START;
                    current_token.data.clear();
                };
            }
            State::RCente => {
                if *next_char == 0x72 {
                    current_token.data.push(*next_char);
                    iter.next();
                    current_token.state = State::RCenter_;
                } else {
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x3C],
                    });
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x2F],
                    });
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x63, 0x65, 0x6E, 0x74, 0x65],
                    });
                    current_token.state = State::START;
                    current_token.data.clear();
                };
            }
            State::RCenter_ => {
                if *next_char == 0x3E {
                    current_token.data.push(*next_char);
                    iter.next();
                    current_token.state = State::RCenter;
                } else {
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x3C],
                    });
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x2F],
                    });
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x63, 0x65, 0x6E, 0x74, 0x65, 0x72],
                    });
                    current_token.state = State::START;
                    current_token.data.clear();
                };
            }
            State::RCenter => {
                current_token.token_type = TokenType::RCenter;
            }
            State::Astr1 => {
                current_token.token_type = TokenType::Astr1;
            }
            State::Low1 => {
                current_token.token_type = TokenType::Low1;
            }
            State::LBo => {
                if *next_char == 0x3E {
                    current_token.data.push(*next_char);
                    iter.next();
                    current_token.state = State::LBold;
                } else {
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x3C],
                    });
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x62],
                    });
                    current_token.state = State::START;
                    current_token.data.clear();
                };
            }
            State::LBold => {
                current_token.token_type = TokenType::LBold;
            }
            State::RBo => {
                if *next_char == 0x3E {
                    current_token.data.push(*next_char);
                    iter.next();
                    current_token.state = State::RBold;
                } else {
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x3C],
                    });
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x2F],
                    });
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x62],
                    });
                    current_token.state = State::START;
                    current_token.data.clear();
                };
            }
            State::RBold => {
                current_token.token_type = TokenType::RBold;
            }
            State::LS => {
                if *next_char == 0x6D {
                    current_token.data.push(*next_char);
                    iter.next();
                    current_token.state = State::LSm;
                } else if *next_char == 0x3E {
                    current_token.data.push(*next_char);
                    iter.next();
                    current_token.state = State::LStrike;
                } else {
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x3C],
                    });
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x73, 0x6D, 0x61, 0x6C, 0x6C],
                    });
                    current_token.state = State::START;
                    current_token.data.clear();
                };
            }
            State::LSm => {
                if *next_char == 0x61 {
                    current_token.data.push(*next_char);
                    iter.next();
                    current_token.state = State::LSma;
                } else {
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x3C],
                    });
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x73, 0x6D],
                    });
                    current_token.state = State::START;
                    current_token.data.clear();
                };
            }
            State::LSma => {
                if *next_char == 0x6C {
                    current_token.data.push(*next_char);
                    iter.next();
                    current_token.state = State::LSmal;
                } else {
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x3C],
                    });
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x73, 0x6D, 0x61],
                    });
                    current_token.state = State::START;
                    current_token.data.clear();
                };
            }
            State::LSmal => {
                if *next_char == 0x6C {
                    current_token.data.push(*next_char);
                    iter.next();
                    current_token.state = State::LSmall_;
                } else {
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x3C],
                    });
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x73, 0x6D, 0x61, 0x6C],
                    });
                    current_token.state = State::START;
                    current_token.data.clear();
                };
            }
            State::LSmall_ => {
                if *next_char == 0x3E {
                    current_token.data.push(*next_char);
                    iter.next();
                    current_token.state = State::LSmall;
                } else {
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x3C],
                    });
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x73, 0x6D, 0x61, 0x6C, 0x6C],
                    });
                    current_token.state = State::START;
                    current_token.data.clear();
                };
            }
            State::LSmall => {
                current_token.token_type = TokenType::LSmall;
            }
            State::RS => {
                if *next_char == 0x6D {
                    current_token.data.push(*next_char);
                    iter.next();
                    current_token.state = State::RSm;
                } else if *next_char == 0x3E {
                    current_token.data.push(*next_char);
                    iter.next();
                    current_token.state = State::RStrike;
                } else {
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x3C],
                    });
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x2F],
                    });
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x73],
                    });
                    current_token.state = State::START;
                    current_token.data.clear();
                };
            }
            State::RSm => {
                if *next_char == 0x61 {
                    current_token.data.push(*next_char);
                    iter.next();
                    current_token.state = State::RSma;
                } else {
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x3C],
                    });
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x2F],
                    });
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x73, 0x6D],
                    });
                    current_token.state = State::START;
                    current_token.data.clear();
                };
            }
            State::RSma => {
                if *next_char == 0x6C {
                    current_token.data.push(*next_char);
                    iter.next();
                    current_token.state = State::RSmal;
                } else {
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x3C],
                    });
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x2F],
                    });
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x73, 0x6D, 0x61],
                    });
                    current_token.state = State::START;
                    current_token.data.clear();
                };
            }
            State::RSmal => {
                if *next_char == 0x6C {
                    current_token.data.push(*next_char);
                    iter.next();
                    current_token.state = State::RSmall_;
                } else {
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x3C],
                    });
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x2F],
                    });
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x73, 0x6D, 0x61, 0x6C],
                    });
                    current_token.state = State::START;
                    current_token.data.clear();
                };
            }
            State::RSmall_ => {
                if *next_char == 0x3E {
                    current_token.data.push(*next_char);
                    iter.next();
                    current_token.state = State::RSmall;
                } else {
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x3C],
                    });
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x2F],
                    });
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x73, 0x6D, 0x61, 0x6C, 0x6C],
                    });
                    current_token.state = State::START;
                    current_token.data.clear();
                };
            }
            State::RSmall => {
                current_token.token_type = TokenType::RSmall;
            }
            State::LIt => {
                if *next_char == 0x3E {
                    current_token.data.push(*next_char);
                    iter.next();
                    current_token.state = State::LItalic;
                } else {
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x3C],
                    });
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x69],
                    });
                    current_token.state = State::START;
                    current_token.data.clear();
                };
            }
            State::LItalic => {
                current_token.token_type = TokenType::LItalic;
            }
            State::RIt => {
                if *next_char == 0x3E {
                    current_token.data.push(*next_char);
                    iter.next();
                    current_token.state = State::RItalic;
                } else {
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x3C],
                    });
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x2F],
                    });
                    tokens.push(Token {
                        token_type: TokenType::InlineCode,
                        data: vec![0x69],
                    });
                    current_token.state = State::START;
                    current_token.data.clear();
                };
            }
            State::RItalic => {
                current_token.token_type = TokenType::RItalic;
            }
            State::Tilda1 => {
                current_token.state = if *next_char == 0x7E {
                    current_token.data.push(*next_char);
                    iter.next();
                    State::Tilde2
                } else {
                    State::Unknown
                };
            }
            State::Tilde2 => {
                current_token.token_type = TokenType::Tilde2;
            }
            State::LStrike => {
                current_token.token_type = TokenType::LStrike;
            }
            State::RStrike => {
                current_token.token_type = TokenType::RStrike;
            }
            State::LInlineMath => {
                current_token.token_type = TokenType::LInlineMath;
            }
            State::RInlineMath => {
                current_token.token_type = TokenType::RInlineMath;
            }
            State::At => {
                current_token.token_type = TokenType::At;
            }
            State::Minus => {
                current_token.token_type = TokenType::Minus;
            }
            State::Dot => {
                current_token.token_type = TokenType::Dot;
            }
            State::Hash => {
                current_token.token_type = TokenType::Hash;
            }
            State::Colon => {
                current_token.token_type = TokenType::Colon;
            }
            State::LE => {
                if *next_char == 0x2F {
                    current_token.state = State::RClose;
                    current_token.data.push(*next_char);
                    iter.next();
                } else if *next_char == 0x63 {
                    current_token.state = State::LC;
                    current_token.data.push(*next_char);
                    iter.next();
                } else if *next_char == 0x62 {
                    current_token.state = State::LBo;
                    current_token.data.push(*next_char);
                    iter.next();
                } else if *next_char == 0x73 {
                    current_token.state = State::LS;
                    current_token.data.push(*next_char);
                    iter.next();
                } else if *next_char == 0x69 {
                    current_token.state = State::LIt;
                    current_token.data.push(*next_char);
                    iter.next();
                } else {
                    current_token.token_type = TokenType::LE;
                }
            }
            State::GT => {
                current_token.token_type = TokenType::GT;
            }
            State::Question => {
                current_token.token_type = TokenType::Question;
            }
            State::Exclamation => {
                current_token.token_type = TokenType::Exclamation;
            }
            State::Dollar => {
                if *next_char == 0x5B {
                    current_token.state = State::Fn;
                    current_token.data.push(*next_char);
                    iter.next();
                } else {
                    current_token.token_type = TokenType::Dollar;
                };
            }
            State::Fn => {
                current_token.token_type = TokenType::Fn;
            }
            State::Equal => {
                current_token.token_type = TokenType::Equal;
            }
            State::Comma => {
                current_token.token_type = TokenType::Comma;
            }
            State::AcuteAccent => {
                current_token.token_type = TokenType::AcuteAccent;
            }
            State::Emoji => {
                current_token.token_type = TokenType::Emoji;
            }
            State::HalfChars => {
                current_token.token_type = TokenType::HalfChars;
            }
            State::Number => {
                current_token.token_type = TokenType::Number;
            }
            State::Other => {
                current_token.token_type = TokenType::Other;
            }
            State::Unknown => {
                let current_char = current_token
                    .data
                    .get(current_token.data.len() - 1)
                    .unwrap();
                if *current_char >= 0x30 && *current_char <= 0x39 {
                    current_token.state = State::Number;
                } else if (*current_char >= 0x41 && *current_char <= 0x5A)
                    || (*current_char >= 0x61 && *current_char <= 0x7A)
                {
                    current_token.state = State::HalfChars;
                } else if *current_char == 0 {
                    // nothing
                    iter.next();
                } else if SINGLE_EMOJI_SINGLE.contains(current_char) {
                    current_token.state = State::Emoji;
                } else if SINGLE_EMOJI_REQ_FE0F.contains(current_char) {
                    current_token.state = State::StateReqFE0F;
                } else if SINGLE_EMOJI_REQ_FE0F_20E3.contains(current_char) {
                    current_token.state = State::StateReqFE0F20E3;
                } else if SINGLE_EMOJI_REQ_BODY_COLOR1.contains(current_char) {
                    current_token.state = State::StateReqBodyColor1;
                } else if SINGLE_EMOJI_REQ_BODY_COLOR2.contains(current_char) {
                    current_token.state = State::StateReqBodyColor2;
                } else if *current_char == 0x1F3F4 {
                    current_token.state = State::State1;
                } else if *current_char == 0x1F1E6 {
                    current_token.state = State::StateFlagA;
                } else if *current_char == 0x1F1E7 {
                    current_token.state = State::StateFlagB;
                } else if *current_char == 0x1F1E8 {
                    current_token.state = State::StateFlagC;
                } else if *current_char == 0x1F1E9 {
                    current_token.state = State::StateFlagD;
                } else if *current_char == 0x1F1EA {
                    current_token.state = State::StateFlagE;
                } else if *current_char == 0x1F1EB {
                    current_token.state = State::StateFlagF;
                } else if *current_char == 0x1F1EC {
                    current_token.state = State::StateFlagG;
                } else if *current_char == 0x1F1ED {
                    current_token.state = State::StateFlagH;
                } else if *current_char == 0x1F1EE {
                    current_token.state = State::StateFlagI;
                } else if *current_char == 0x1F1EF {
                    current_token.state = State::StateFlagJ;
                } else if *current_char == 0x1F1F0 {
                    current_token.state = State::StateFlagK;
                } else if *current_char == 0x1F1F1 {
                    current_token.state = State::StateFlagL;
                } else if *current_char == 0x1F1F2 {
                    current_token.state = State::StateFlagM;
                } else if *current_char == 0x1F1F3 {
                    current_token.state = State::StateFlagN;
                } else if *current_char == 0x1F1F4 {
                    current_token.state = State::StateFlagO;
                } else if *current_char == 0x1F1F5 {
                    current_token.state = State::StateFlagP;
                } else if *current_char == 0x1F1F6 {
                    current_token.state = State::StateFlagQ;
                } else if *current_char == 0x1F1F7 {
                    current_token.state = State::StateFlagR;
                } else if *current_char == 0x1F1F8 {
                    current_token.state = State::StateFlagS;
                } else if *current_char == 0x1F1F9 {
                    current_token.state = State::StateFlagT;
                } else if *current_char == 0x1F1FA {
                    current_token.state = State::StateFlagU;
                } else if *current_char == 0x1F1FB {
                    current_token.state = State::StateFlagV;
                } else if *current_char == 0x1F1FC {
                    current_token.state = State::StateFlagW;
                } else if *current_char == 0x1F1FD {
                    current_token.state = State::StateFlagX;
                } else if *current_char == 0x1F1FE {
                    current_token.state = State::StateFlagY;
                } else if *current_char == 0x1F1FF {
                    current_token.state = State::StateFlagZ;
                } else if *current_char == 0x200D {
                    current_token.state = State::_200D;
                } else if *current_char == 0x0023 {
                    current_token.state = State::StateHash;
                } else if *current_char == 0x002A {
                    current_token.state = State::StateAstr;
                } else {
                    current_token.state = State::Other;
                }
            }
            State::StateReqFE0F => {
                if *next_char == 0xFE0F {
                    current_token.state = State::Emoji;
                    current_token.data.push(*next_char);
                    iter.next();
                } else {
                    current_token.state = State::Other;
                }
            }
            State::StateReqFE0F20E3 => {
                if *next_char == 0xFE0F {
                    current_token.state = State::StateReq20E3;
                    current_token.data.push(*next_char);
                    iter.next();
                } else {
                    current_token.state = State::Other;
                }
            }
            State::StateReq20E3 => {
                if *next_char == 0x20E3 {
                    current_token.state = State::Emoji;
                    current_token.data.push(*next_char);
                    iter.next();
                } else {
                    current_token.state = State::Other;
                }
            }
            State::StateReqBodyColor1 => {
                if BODY_COLOR.contains(next_char) {
                    current_token.state = State::Emoji;
                    current_token.data.push(*next_char);
                    iter.next();
                } else {
                    current_token.state = State::Emoji;
                }
            }
            State::StateReqBodyColor2 => {
                if BODY_COLOR.contains(next_char) {
                    current_token.state = State::Emoji;
                    current_token.data.push(*next_char);
                    iter.next();
                } else {
                    current_token.state = State::Other;
                }
            }
            State::State1 => {
                if *next_char == 0x0067 {
                    current_token.state = State::State2;
                    current_token.data.push(*next_char);
                    iter.next();
                } else {
                    current_token.state = State::Emoji;
                }
            }
            State::State2 => {
                if *next_char == 0x0062 {
                    current_token.state = State::State3;
                    current_token.data.push(*next_char);
                    iter.next();
                } else {
                    tokens.push(Token {
                        token_type: TokenType::Emoji,
                        data: vec![0x1F3F4],
                    });
                    tokens.push(Token {
                        token_type: TokenType::Other,
                        data: vec![0x00],
                    });
                    current_token.state = State::START;
                    current_token.data.clear();
                }
            }
            State::State3 => {
                if *next_char == 0x0065 {
                    current_token.state = State::State4_1;
                    current_token.data.push(*next_char);
                    iter.next();
                } else if *next_char == 0x0073 {
                    current_token.state = State::State4_2;
                    current_token.data.push(*next_char);
                    iter.next();
                } else if *next_char == 0x0077 {
                    current_token.state = State::State4_3;
                    current_token.data.push(*next_char);
                    iter.next();
                } else {
                    tokens.push(Token {
                        token_type: TokenType::Emoji,
                        data: vec![0x1F3F4],
                    });
                    tokens.push(Token {
                        token_type: TokenType::Other,
                        data: current_token.data[1..current_token.data.len() - 1].to_vec(),
                    });
                    current_token.state = State::START;
                    current_token.data.clear();
                }
            }
            State::State4_1 => {
                if *next_char == 0x006E {
                    current_token.state = State::State5_1;
                    current_token.data.push(*next_char);
                    iter.next();
                } else {
                    tokens.push(Token {
                        token_type: TokenType::Emoji,
                        data: vec![0x1F3F4],
                    });
                    tokens.push(Token {
                        token_type: TokenType::Other,
                        data: current_token.data[1..current_token.data.len() - 1].to_vec(),
                    });
                    current_token.state = State::START;
                    current_token.data.clear();
                }
            }
            State::State4_2 => {
                if *next_char == 0x0063 {
                    current_token.state = State::State5_2;
                    current_token.data.push(*next_char);
                    iter.next();
                } else {
                    tokens.push(Token {
                        token_type: TokenType::Emoji,
                        data: vec![0x1F3F4],
                    });
                    tokens.push(Token {
                        token_type: TokenType::Other,
                        data: current_token.data[1..current_token.data.len() - 1].to_vec(),
                    });
                    current_token.state = State::START;
                    current_token.data.clear();
                }
            }
            State::State4_3 => {
                if *next_char == 0x006C {
                    current_token.state = State::State5_3;
                    current_token.data.push(*next_char);
                    iter.next();
                } else {
                    tokens.push(Token {
                        token_type: TokenType::Emoji,
                        data: vec![0x1F3F4],
                    });
                    tokens.push(Token {
                        token_type: TokenType::Other,
                        data: current_token.data[1..current_token.data.len() - 1].to_vec(),
                    });
                    current_token.state = State::START;
                    current_token.data.clear();
                }
            }
            State::State5_1 => {
                if *next_char == 0x0067 {
                    current_token.state = State::State6;
                    current_token.data.push(*next_char);
                    iter.next();
                } else {
                    tokens.push(Token {
                        token_type: TokenType::Emoji,
                        data: vec![0x1F3F4],
                    });
                    tokens.push(Token {
                        token_type: TokenType::Other,
                        data: current_token.data[1..current_token.data.len() - 1].to_vec(),
                    });
                    current_token.state = State::START;
                    current_token.data.clear();
                }
            }
            State::State5_2 => {
                if *next_char == 0x0074 {
                    current_token.state = State::State6;
                    current_token.data.push(*next_char);
                    iter.next();
                } else {
                    tokens.push(Token {
                        token_type: TokenType::Emoji,
                        data: vec![0x1F3F4],
                    });
                    tokens.push(Token {
                        token_type: TokenType::Other,
                        data: current_token.data[1..current_token.data.len() - 1].to_vec(),
                    });
                    current_token.state = State::START;
                    current_token.data.clear();
                }
            }
            State::State5_3 => {
                if *next_char == 0x0073 {
                    current_token.state = State::State6;
                    current_token.data.push(*next_char);
                    iter.next();
                } else {
                    tokens.push(Token {
                        token_type: TokenType::Emoji,
                        data: vec![0x1F3F4],
                    });
                    tokens.push(Token {
                        token_type: TokenType::Other,
                        data: current_token.data[1..current_token.data.len() - 1].to_vec(),
                    });
                    current_token.state = State::START;
                    current_token.data.clear();
                }
            }
            State::State6 => {
                if *next_char == 0x007F {
                    current_token.state = State::Emoji;
                    current_token.data.push(*next_char);
                    iter.next();
                } else {
                    tokens.push(Token {
                        token_type: TokenType::Emoji,
                        data: vec![0x1F3F4],
                    });
                    tokens.push(Token {
                        token_type: TokenType::Other,
                        data: current_token.data[1..current_token.data.len() - 1].to_vec(),
                    });
                    current_token.state = State::START;
                    current_token.data.clear();
                }
            }
            State::StateFlagA => {
                if SINGLE_EMOJI_FLAG_A.contains(next_char) {
                    current_token.state = State::Emoji;
                    current_token.data.push(*next_char);
                    iter.next();
                } else {
                    current_token.state = State::Other;
                }
            }
            State::StateFlagB => {
                if SINGLE_EMOJI_FLAG_B.contains(next_char) {
                    current_token.state = State::Emoji;
                    current_token.data.push(*next_char);
                    iter.next();
                } else {
                    current_token.state = State::Other;
                }
            }
            State::StateFlagC => {
                if SINGLE_EMOJI_FLAG_C.contains(next_char) {
                    current_token.state = State::Emoji;
                    current_token.data.push(*next_char);
                    iter.next();
                } else {
                    current_token.state = State::Other;
                }
            }
            State::StateFlagD => {
                if SINGLE_EMOJI_FLAG_D.contains(next_char) {
                    current_token.state = State::Emoji;
                    current_token.data.push(*next_char);
                    iter.next();
                } else {
                    current_token.state = State::Other;
                }
            }
            State::StateFlagE => {
                if SINGLE_EMOJI_FLAG_E.contains(next_char) {
                    current_token.state = State::Emoji;
                    current_token.data.push(*next_char);
                    iter.next();
                } else {
                    current_token.state = State::Other;
                }
            }
            State::StateFlagF => {
                if SINGLE_EMOJI_FLAG_F.contains(next_char) {
                    current_token.state = State::Emoji;
                    current_token.data.push(*next_char);
                    iter.next();
                } else {
                    current_token.state = State::Other;
                }
            }
            State::StateFlagG => {
                if SINGLE_EMOJI_FLAG_G.contains(next_char) {
                    current_token.state = State::Emoji;
                    current_token.data.push(*next_char);
                    iter.next();
                } else {
                    current_token.state = State::Other;
                }
            }
            State::StateFlagH => {
                if SINGLE_EMOJI_FLAG_H.contains(next_char) {
                    current_token.state = State::Emoji;
                    current_token.data.push(*next_char);
                    iter.next();
                } else {
                    current_token.state = State::Other;
                }
            }
            State::StateFlagI => {
                if SINGLE_EMOJI_FLAG_I.contains(next_char) {
                    current_token.state = State::Emoji;
                    current_token.data.push(*next_char);
                    iter.next();
                } else {
                    current_token.state = State::Other;
                }
            }
            State::StateFlagJ => {
                if SINGLE_EMOJI_FLAG_J.contains(next_char) {
                    current_token.state = State::Emoji;
                    current_token.data.push(*next_char);
                    iter.next();
                } else {
                    current_token.state = State::Other;
                }
            }
            State::StateFlagK => {
                if SINGLE_EMOJI_FLAG_K.contains(next_char) {
                    current_token.state = State::Emoji;
                    current_token.data.push(*next_char);
                    iter.next();
                } else {
                    current_token.state = State::Other;
                }
            }
            State::StateFlagL => {
                if SINGLE_EMOJI_FLAG_L.contains(next_char) {
                    current_token.state = State::Emoji;
                    current_token.data.push(*next_char);
                    iter.next();
                } else {
                    current_token.state = State::Other;
                }
            }
            State::StateFlagM => {
                if SINGLE_EMOJI_FLAG_M.contains(next_char) {
                    current_token.state = State::Emoji;
                    current_token.data.push(*next_char);
                    iter.next();
                } else {
                    current_token.state = State::Other;
                }
            }
            State::StateFlagN => {
                if SINGLE_EMOJI_FLAG_N.contains(next_char) {
                    current_token.state = State::Emoji;
                    current_token.data.push(*next_char);
                    iter.next();
                } else {
                    current_token.state = State::Other;
                }
            }
            State::StateFlagO => {
                if SINGLE_EMOJI_FLAG_O.contains(next_char) {
                    current_token.state = State::Emoji;
                    current_token.data.push(*next_char);
                    iter.next();
                } else {
                    current_token.state = State::Other;
                }
            }
            State::StateFlagP => {
                if SINGLE_EMOJI_FLAG_P.contains(next_char) {
                    current_token.state = State::Emoji;
                    current_token.data.push(*next_char);
                    iter.next();
                } else {
                    current_token.state = State::Other;
                }
            }
            State::StateFlagQ => {
                if SINGLE_EMOJI_FLAG_Q.contains(next_char) {
                    current_token.state = State::Emoji;
                    current_token.data.push(*next_char);
                    iter.next();
                } else {
                    current_token.state = State::Other;
                }
            }
            State::StateFlagR => {
                if SINGLE_EMOJI_FLAG_R.contains(next_char) {
                    current_token.state = State::Emoji;
                    current_token.data.push(*next_char);
                    iter.next();
                } else {
                    current_token.state = State::Other;
                }
            }
            State::StateFlagS => {
                if SINGLE_EMOJI_FLAG_S.contains(next_char) {
                    current_token.state = State::Emoji;
                    current_token.data.push(*next_char);
                    iter.next();
                } else {
                    current_token.state = State::Other;
                }
            }
            State::StateFlagT => {
                if SINGLE_EMOJI_FLAG_T.contains(next_char) {
                    current_token.state = State::Emoji;
                    current_token.data.push(*next_char);
                    iter.next();
                } else {
                    current_token.state = State::Other;
                }
            }
            State::StateFlagU => {
                if SINGLE_EMOJI_FLAG_U.contains(next_char) {
                    current_token.state = State::Emoji;
                    current_token.data.push(*next_char);
                    iter.next();
                } else {
                    current_token.state = State::Other;
                }
            }
            State::StateFlagV => {
                if SINGLE_EMOJI_FLAG_V.contains(next_char) {
                    current_token.state = State::Emoji;
                    current_token.data.push(*next_char);
                    iter.next();
                } else {
                    current_token.state = State::Other;
                }
            }
            State::StateFlagW => {
                if SINGLE_EMOJI_FLAG_W.contains(next_char) {
                    current_token.state = State::Emoji;
                    current_token.data.push(*next_char);
                    iter.next();
                } else {
                    current_token.state = State::Other;
                }
            }
            State::StateFlagX => {
                if SINGLE_EMOJI_FLAG_X.contains(next_char) {
                    current_token.state = State::Emoji;
                    current_token.data.push(*next_char);
                    iter.next();
                } else {
                    current_token.state = State::Other;
                }
            }
            State::StateFlagY => {
                if SINGLE_EMOJI_FLAG_Y.contains(next_char) {
                    current_token.state = State::Emoji;
                    current_token.data.push(*next_char);
                    iter.next();
                } else {
                    current_token.state = State::Other;
                }
            }
            State::StateFlagZ => {
                if SINGLE_EMOJI_FLAG_Z.contains(next_char) {
                    current_token.state = State::Emoji;
                    current_token.data.push(*next_char);
                    iter.next();
                } else {
                    current_token.state = State::Other;
                }
            }
            State::StateHash => {
                if *next_char == 0xFE0F {
                    current_token.state = State::StateHash2;
                    current_token.data.push(*next_char);
                    iter.next();
                } else {
                    current_token.state = State::Hash;
                }
            }
            State::StateHash2 => {
                if *next_char == 0x20E3 {
                    current_token.state = State::Emoji;
                    current_token.data.push(*next_char);
                    iter.next();
                } else {
                    tokens.push(Token {
                        token_type: TokenType::Hash,
                        data: vec![0x23],
                    });
                    tokens.push(Token {
                        token_type: TokenType::Other,
                        data: vec![0xFE0F, 0x20E3],
                    });
                    current_token.state = State::START;
                    current_token.data.clear();
                }
            }
            State::StateAstr => {
                if *next_char == 0xFE0F {
                    current_token.state = State::StateAstr2;
                    current_token.data.push(*next_char);
                    iter.next();
                } else {
                    current_token.state = State::Astr1;
                }
            }
            State::StateAstr2 => {
                if *next_char == 0x20E3 {
                    current_token.state = State::Emoji;
                    current_token.data.push(*next_char);
                    iter.next();
                } else {
                    tokens.push(Token {
                        token_type: TokenType::Astr1,
                        data: vec![0x2A],
                    });
                    tokens.push(Token {
                        token_type: TokenType::Other,
                        data: vec![0xFE0F, 0x20E3],
                    });
                    current_token.state = State::START;
                    current_token.data.clear();
                }
            }
            State::_200D => {
                current_token.token_type = TokenType::_200D;
            }
        };
        if !matches!(current_token.token_type, TokenType::Undefined) {
            // if matches!(current_token.token_type, TokenType::Undefined) {
            //     panic!(
            //         "token_typeが未定義, current: {:#?}, last: {:#?}",
            //         current_token,
            //         tokens.get(tokens.len() - 1)
            //     );
            // }
            tokens.push(Token {
                token_type: current_token.token_type,
                data: current_token.data,
            });
            current_token = TToken {
                token_type: TokenType::Undefined,
                state: State::START,
                data: vec![],
            };
        }
    }
    tokens
}

fn join_chars(dat: Vec<Token>) -> Vec<Token> {
    let mut t_dat = vec![];
    let mut last_token: Token = Token {
        token_type: TokenType::Space,
        data: vec![],
    };
    let mut last_was_200d = false;
    let mut has_last_token = false;
    for mut d in dat {
        if matches!(d.token_type, TokenType::_200D) {
            if !last_was_200d && matches!(last_token.token_type, TokenType::Emoji) {
                last_was_200d = true;
            } else {
                if has_last_token {
                    t_dat.push(last_token);
                }
                last_token = d.clone();
                last_token.token_type = TokenType::Other;
                last_was_200d = false;
                has_last_token = true;
            }
            continue;
        } else if last_was_200d && !matches!(last_token.token_type, TokenType::Emoji) {
            d.token_type = TokenType::Other;
        }
        match d.token_type {
            TokenType::HalfChars => {
                if has_last_token {
                    if matches!(last_token.token_type, TokenType::HalfChars) {
                        last_token.data.append(&mut d.data);
                    } else {
                        t_dat.push(last_token.clone());
                        last_token = d;
                    }
                } else {
                    last_token = d;
                }
                has_last_token = true;
            }
            TokenType::Number => {
                if has_last_token {
                    if matches!(last_token.token_type, TokenType::Number) {
                        last_token.data.append(&mut d.data);
                    } else {
                        t_dat.push(last_token.clone());
                        last_token = d;
                    }
                } else {
                    last_token = d;
                }
                has_last_token = true;
            }
            TokenType::Other => {
                if has_last_token {
                    if matches!(last_token.token_type, TokenType::Other) {
                        last_token.data.append(&mut d.data);
                    } else {
                        t_dat.push(last_token.clone());
                        last_token = d;
                    }
                } else {
                    last_token = d;
                }
                has_last_token = true;
            }
            TokenType::Emoji => {
                if has_last_token {
                    if last_was_200d {
                        last_was_200d = false;
                        last_token.data.push(0x200D);
                        last_token.data.append(&mut d.data);
                    } else {
                        t_dat.push(last_token.clone());
                        last_token = d;
                    }
                } else {
                    last_token = d;
                }
                has_last_token = true;
            }
            _ => {
                if has_last_token {
                    t_dat.push(last_token.clone());
                    has_last_token = false;
                }
                t_dat.push(d);
            }
        }
    }
    if has_last_token {
        t_dat.push(last_token.clone());
    }
    if last_was_200d {
        t_dat.push(Token {
            token_type: TokenType::Other,
            data: vec![0x200D],
        });
    }
    t_dat
}

pub fn tokenize_all(s: String) -> Vec<Token> {
    let un = str2unicode(&s);
    let rs = tokenizer(un);
    join_chars(rs)
}

#[cfg(test)]
mod tests {
    use std::cmp::max_by;

    use crate::internal::tokenizer::{Token, TokenType, tokenize_all};

    fn assert(a: Vec<Token>, b: Vec<Token>) {
        if a.len() != b.len() {
            panic!("length is not equal: left: {}, right: {}", a.len(), b.len());
        }
        let len = max_by(a.len(), b.len(), |x: &usize, y: &usize| x.cmp(y));
        for i in 0_usize..len {
            let da = a.get(i).unwrap();
            let db = b.get(i).unwrap();
            if da.token_type != db.token_type {
                panic!(
                    "token_type is not equal at index {}: left: {:#?}, right: {:#?}",
                    i, da.token_type, db.token_type
                );
            }
            if da.data.len() != db.data.len() {
                panic!(
                    "data length is not equal at index {}: left: {}, right: {}",
                    i,
                    da.data.len(),
                    db.data.len()
                );
            }
            let len2 = max_by(da.data.len(), db.data.len(), |x: &usize, y: &usize| {
                x.cmp(y)
            });
            for i2 in 0_usize..len2 {
                let d2a = da.data.get(i2).unwrap();
                let d2b = db.data.get(i2).unwrap();
                if d2a != d2b {
                    panic!(
                        "data is not equal at index {}: left: {:?}, right: {:?}",
                        i, da.data, db.data
                    );
                }
            }
        }
    }

    #[test]
    fn space1() {
        let input = " abc".to_string();
        let output = vec![
            Token {
                token_type: TokenType::Space,
                data: vec![0x20],
            },
            Token {
                token_type: TokenType::HalfChars,
                data: vec![0x61, 0x62, 0x63],
            },
        ];
        assert(tokenize_all(input), output);
    }

    #[test]
    fn space2() {
        let input = "　abc".to_string();
        let output = vec![
            Token {
                token_type: TokenType::Space,
                data: vec![0x3000],
            },
            Token {
                token_type: TokenType::HalfChars,
                data: vec![0x61, 0x62, 0x63],
            },
        ];
        assert(tokenize_all(input), output);
    }

    #[test]
    fn space3() {
        let input = "\tabc".to_string();
        let output = vec![
            Token {
                token_type: TokenType::Space,
                data: vec![0x9],
            },
            Token {
                token_type: TokenType::HalfChars,
                data: vec![0x61, 0x62, 0x63],
            },
        ];
        assert(tokenize_all(input), output);
    }

    #[test]
    fn return1() {
        let input = "\r\nabc".to_string();
        let output = vec![
            Token {
                token_type: TokenType::Return,
                data: vec![0xD, 0xA],
            },
            Token {
                token_type: TokenType::HalfChars,
                data: vec![0x61, 0x62, 0x63],
            },
        ];
        assert(tokenize_all(input), output);
    }

    #[test]
    fn return2() {
        let input = "\nabc".to_string();
        let output = vec![
            Token {
                token_type: TokenType::Return,
                data: vec![0xA],
            },
            Token {
                token_type: TokenType::HalfChars,
                data: vec![0x61, 0x62, 0x63],
            },
        ];
        assert(tokenize_all(input), output);
    }

    #[test]
    fn return3_fail() {
        let input = "\rabc".to_string();
        let output = vec![
            Token {
                token_type: TokenType::Other,
                data: vec![0xD],
            },
            Token {
                token_type: TokenType::HalfChars,
                data: vec![0x61, 0x62, 0x63],
            },
        ];
        assert(tokenize_all(input), output);
    }

    #[test]
    fn gt() {
        let input = ">abc".to_string();
        let output = vec![
            Token {
                token_type: TokenType::GT,
                data: vec![0x3E],
            },
            Token {
                token_type: TokenType::HalfChars,
                data: vec![0x61, 0x62, 0x63],
            },
        ];
        assert(tokenize_all(input), output);
    }

    #[test]
    fn search1() {
        let input = "searchabc".to_string();
        let output = vec![
            Token {
                token_type: TokenType::Search,
                data: vec![0x73, 0x65, 0x61, 0x72, 0x63, 0x68],
            },
            Token {
                token_type: TokenType::HalfChars,
                data: vec![0x61, 0x62, 0x63],
            },
        ];
        assert(tokenize_all(input), output);
    }

    #[test]
    fn search2() {
        let input = "SEARCHabc".to_string();
        let output = vec![
            Token {
                token_type: TokenType::Search,
                data: vec![0x53, 0x45, 0x41, 0x52, 0x43, 0x48],
            },
            Token {
                token_type: TokenType::HalfChars,
                data: vec![0x61, 0x62, 0x63],
            },
        ];
        assert(tokenize_all(input), output);
    }

    #[test]
    fn search3() {
        let input = "検索abc".to_string();
        let output = vec![
            Token {
                token_type: TokenType::Search,
                data: vec![0x691C, 0x7D22],
            },
            Token {
                token_type: TokenType::HalfChars,
                data: vec![0x61, 0x62, 0x63],
            },
        ];
        assert(tokenize_all(input), output);
    }

    #[test]
    fn lb() {
        let input = "[abc".to_string();
        let output = vec![
            Token {
                token_type: TokenType::LB,
                data: vec![0x5B],
            },
            Token {
                token_type: TokenType::HalfChars,
                data: vec![0x61, 0x62, 0x63],
            },
        ];
        assert(tokenize_all(input), output);
    }

    #[test]
    fn rb() {
        let input = "]abc".to_string();
        let output = vec![
            Token {
                token_type: TokenType::RB,
                data: vec![0x5D],
            },
            Token {
                token_type: TokenType::HalfChars,
                data: vec![0x61, 0x62, 0x63],
            },
        ];
        assert(tokenize_all(input), output);
    }

    #[test]
    fn lp() {
        let input = "(abc".to_string();
        let output = vec![
            Token {
                token_type: TokenType::LP,
                data: vec![0x28],
            },
            Token {
                token_type: TokenType::HalfChars,
                data: vec![0x61, 0x62, 0x63],
            },
        ];
        assert(tokenize_all(input), output);
    }

    #[test]
    fn rp() {
        let input = ")abc".to_string();
        let output = vec![
            Token {
                token_type: TokenType::RP,
                data: vec![0x29],
            },
            Token {
                token_type: TokenType::HalfChars,
                data: vec![0x61, 0x62, 0x63],
            },
        ];
        assert(tokenize_all(input), output);
    }

    #[test]
    fn code1() {
        let input = "`abc".to_string();
        let output = vec![
            Token {
                token_type: TokenType::InlineCode,
                data: vec![0x60],
            },
            Token {
                token_type: TokenType::HalfChars,
                data: vec![0x61, 0x62, 0x63],
            },
        ];
        assert(tokenize_all(input), output);
    }

    #[test]
    fn code2() {
        let input = "``abc".to_string();
        let output = vec![
            Token {
                token_type: TokenType::InlineCode,
                data: vec![0x60],
            },
            Token {
                token_type: TokenType::InlineCode,
                data: vec![0x60],
            },
            Token {
                token_type: TokenType::HalfChars,
                data: vec![0x61, 0x62, 0x63],
            },
        ];
        assert(tokenize_all(input), output);
    }

    #[test]
    fn code3() {
        let input = "```abc".to_string();
        let output = vec![
            Token {
                token_type: TokenType::CodeBlock,
                data: vec![0x60, 0x60, 0x60],
            },
            Token {
                token_type: TokenType::HalfChars,
                data: vec![0x61, 0x62, 0x63],
            },
        ];
        assert(tokenize_all(input), output);
    }

    #[test]
    fn le() {
        let input = "<abc".to_string();
        let output = vec![
            Token {
                token_type: TokenType::LE,
                data: vec![0x3C],
            },
            Token {
                token_type: TokenType::HalfChars,
                data: vec![0x61, 0x62, 0x63],
            },
        ];
        assert(tokenize_all(input), output);
    }

    #[test]
    fn low1() {
        let input = "_abc".to_string();
        let output = vec![
            Token {
                token_type: TokenType::Low1,
                data: vec![0x5F],
            },
            Token {
                token_type: TokenType::HalfChars,
                data: vec![0x61, 0x62, 0x63],
            },
        ];
        assert(tokenize_all(input), output);
    }

    #[test]
    fn low2() {
        let input = "__abc".to_string();
        let output = vec![
            Token {
                token_type: TokenType::Low1,
                data: vec![0x5F],
            },
            Token {
                token_type: TokenType::Low1,
                data: vec![0x5F],
            },
            Token {
                token_type: TokenType::HalfChars,
                data: vec![0x61, 0x62, 0x63],
            },
        ];
        assert(tokenize_all(input), output);
    }

    #[test]
    fn tilda1() {
        let input = "~abc".to_string();
        let output = vec![
            Token {
                token_type: TokenType::Other,
                data: vec![0x7E],
            },
            Token {
                token_type: TokenType::HalfChars,
                data: vec![0x61, 0x62, 0x63],
            },
        ];
        assert(tokenize_all(input), output);
    }

    #[test]
    fn tilda2() {
        let input = "~~abc".to_string();
        let output = vec![
            Token {
                token_type: TokenType::Tilde2,
                data: vec![0x7E, 0x7E],
            },
            Token {
                token_type: TokenType::HalfChars,
                data: vec![0x61, 0x62, 0x63],
            },
        ];
        assert(tokenize_all(input), output);
    }

    #[test]
    fn at() {
        let input = "@abc".to_string();
        let output = vec![
            Token {
                token_type: TokenType::At,
                data: vec![0x40],
            },
            Token {
                token_type: TokenType::HalfChars,
                data: vec![0x61, 0x62, 0x63],
            },
        ];
        assert(tokenize_all(input), output);
    }

    #[test]
    fn minus() {
        let input = "-abc".to_string();
        let output = vec![
            Token {
                token_type: TokenType::Minus,
                data: vec![0x2D],
            },
            Token {
                token_type: TokenType::HalfChars,
                data: vec![0x61, 0x62, 0x63],
            },
        ];
        assert(tokenize_all(input), output);
    }

    #[test]
    fn dot() {
        let input = ".abc".to_string();
        let output = vec![
            Token {
                token_type: TokenType::Dot,
                data: vec![0x2E],
            },
            Token {
                token_type: TokenType::HalfChars,
                data: vec![0x61, 0x62, 0x63],
            },
        ];
        assert(tokenize_all(input), output);
    }

    #[test]
    fn colon() {
        let input = ":abc".to_string();
        let output = vec![
            Token {
                token_type: TokenType::Colon,
                data: vec![0x3A],
            },
            Token {
                token_type: TokenType::HalfChars,
                data: vec![0x61, 0x62, 0x63],
            },
        ];
        assert(tokenize_all(input), output);
    }

    #[test]
    fn question() {
        let input = "?abc".to_string();
        let output = vec![
            Token {
                token_type: TokenType::Question,
                data: vec![0x3F],
            },
            Token {
                token_type: TokenType::HalfChars,
                data: vec![0x61, 0x62, 0x63],
            },
        ];
        assert(tokenize_all(input), output);
    }

    #[test]
    fn exclamation() {
        let input = "!abc".to_string();
        let output = vec![
            Token {
                token_type: TokenType::Exclamation,
                data: vec![0x21],
            },
            Token {
                token_type: TokenType::HalfChars,
                data: vec![0x61, 0x62, 0x63],
            },
        ];
        assert(tokenize_all(input), output);
    }

    #[test]
    fn dollar() {
        let input = "$abc".to_string();
        let output = vec![
            Token {
                token_type: TokenType::Dollar,
                data: vec![0x24],
            },
            Token {
                token_type: TokenType::HalfChars,
                data: vec![0x61, 0x62, 0x63],
            },
        ];
        assert(tokenize_all(input), output);
    }

    #[test]
    fn equal() {
        let input = "=abc".to_string();
        let output = vec![
            Token {
                token_type: TokenType::Equal,
                data: vec![0x3D],
            },
            Token {
                token_type: TokenType::HalfChars,
                data: vec![0x61, 0x62, 0x63],
            },
        ];
        assert(tokenize_all(input), output);
    }

    #[test]
    fn comma() {
        let input = ",abc".to_string();
        let output = vec![
            Token {
                token_type: TokenType::Comma,
                data: vec![0x2C],
            },
            Token {
                token_type: TokenType::HalfChars,
                data: vec![0x61, 0x62, 0x63],
            },
        ];
        assert(tokenize_all(input), output);
    }

    #[test]
    fn l_math_block() {
        let input = "\\[abc".to_string();
        let output = vec![
            Token {
                token_type: TokenType::LMathBlock,
                data: vec![0x5C, 0x5B],
            },
            Token {
                token_type: TokenType::HalfChars,
                data: vec![0x61, 0x62, 0x63],
            },
        ];
        assert(tokenize_all(input), output);
    }

    #[test]
    fn r_math_block() {
        let input = "\\]abc".to_string();
        let output = vec![
            Token {
                token_type: TokenType::RMathBlock,
                data: vec![0x5C, 0x5D],
            },
            Token {
                token_type: TokenType::HalfChars,
                data: vec![0x61, 0x62, 0x63],
            },
        ];
        assert(tokenize_all(input), output);
    }

    #[test]
    fn l_center() {
        let input = "<center>abc".to_string();
        let output = vec![
            Token {
                token_type: TokenType::LCenter,
                data: vec![
                    0x003C, 0x0063, 0x0065, 0x006E, 0x0074, 0x0065, 0x0072, 0x003E,
                ],
            },
            Token {
                token_type: TokenType::HalfChars,
                data: vec![0x61, 0x62, 0x63],
            },
        ];
        assert(tokenize_all(input), output);
    }

    #[test]
    fn r_center() {
        let input = "</center>abc".to_string();
        let output = vec![
            Token {
                token_type: TokenType::RCenter,
                data: vec![
                    0x003C, 0x002F, 0x0063, 0x0065, 0x006E, 0x0074, 0x0065, 0x0072, 0x003E,
                ],
            },
            Token {
                token_type: TokenType::HalfChars,
                data: vec![0x61, 0x62, 0x63],
            },
        ];
        assert(tokenize_all(input), output);
    }

    #[test]
    fn l_bold() {
        let input = "<b>abc".to_string();
        let output = vec![
            Token {
                token_type: TokenType::LBold,
                data: vec![0x003C, 0x0062, 0x003E],
            },
            Token {
                token_type: TokenType::HalfChars,
                data: vec![0x61, 0x62, 0x63],
            },
        ];
        assert(tokenize_all(input), output);
    }

    #[test]
    fn r_bold() {
        let input = "</b>abc".to_string();
        let output = vec![
            Token {
                token_type: TokenType::RBold,
                data: vec![0x003C, 0x002F, 0x0062, 0x003E],
            },
            Token {
                token_type: TokenType::HalfChars,
                data: vec![0x61, 0x62, 0x63],
            },
        ];
        assert(tokenize_all(input), output);
    }

    #[test]
    fn l_small() {
        let input = "<small>abc".to_string();
        let output = vec![
            Token {
                token_type: TokenType::LSmall,
                data: vec![0x003C, 0x0073, 0x006D, 0x0061, 0x006C, 0x006C, 0x003E],
            },
            Token {
                token_type: TokenType::HalfChars,
                data: vec![0x61, 0x62, 0x63],
            },
        ];
        assert(tokenize_all(input), output);
    }

    #[test]
    fn r_small() {
        let input = "</small>abc".to_string();
        let output = vec![
            Token {
                token_type: TokenType::RSmall,
                data: vec![
                    0x003C, 0x002F, 0x0073, 0x006D, 0x0061, 0x006C, 0x006C, 0x003E,
                ],
            },
            Token {
                token_type: TokenType::HalfChars,
                data: vec![0x61, 0x62, 0x63],
            },
        ];
        assert(tokenize_all(input), output);
    }

    #[test]
    fn l_italic() {
        let input = "<i>abc".to_string();
        let output = vec![
            Token {
                token_type: TokenType::LItalic,
                data: vec![0x003C, 0x0069, 0x003E],
            },
            Token {
                token_type: TokenType::HalfChars,
                data: vec![0x61, 0x62, 0x63],
            },
        ];
        assert(tokenize_all(input), output);
    }

    #[test]
    fn r_italic() {
        let input = "</i>abc".to_string();
        let output = vec![
            Token {
                token_type: TokenType::RItalic,
                data: vec![0x003C, 0x002F, 0x0069, 0x003E],
            },
            Token {
                token_type: TokenType::HalfChars,
                data: vec![0x61, 0x62, 0x63],
            },
        ];
        assert(tokenize_all(input), output);
    }

    #[test]
    fn l_strike() {
        let input = "<s>abc".to_string();
        let output = vec![
            Token {
                token_type: TokenType::LStrike,
                data: vec![0x003C, 0x0073, 0x003E],
            },
            Token {
                token_type: TokenType::HalfChars,
                data: vec![0x61, 0x62, 0x63],
            },
        ];
        assert(tokenize_all(input), output);
    }

    #[test]
    fn r_strike() {
        let input = "</s>abc".to_string();
        let output = vec![
            Token {
                token_type: TokenType::RStrike,
                data: vec![0x003C, 0x002F, 0x0073, 0x003E],
            },
            Token {
                token_type: TokenType::HalfChars,
                data: vec![0x61, 0x62, 0x63],
            },
        ];
        assert(tokenize_all(input), output);
    }

    #[test]
    fn half_chars() {
        let input = "`abcdefghijklmnopqrstuvwxyz{".to_string();
        let output = vec![
            Token {
                token_type: TokenType::InlineCode,
                data: vec![0x0060],
            },
            Token {
                token_type: TokenType::HalfChars,
                data: vec![
                    0x0061, 0x0062, 0x0063, 0x0064, 0x0065, 0x0066, 0x0067, 0x0068, 0x0069, 0x006A,
                    0x006B, 0x006C, 0x006D, 0x006E, 0x006F, 0x0070, 0x0071, 0x0072, 0x0073, 0x0074,
                    0x0075, 0x0076, 0x0077, 0x0078, 0x0079, 0x007A,
                ],
            },
            Token {
                token_type: TokenType::Other,
                data: vec![0x007B],
            },
        ];
        assert(tokenize_all(input), output);
    }

    #[test]
    fn number() {
        let input = "/0123456789:".to_string();
        let output = vec![
            Token {
                token_type: TokenType::Other,
                data: vec![0x002F],
            },
            Token {
                token_type: TokenType::Number,
                data: vec![
                    0x0030, 0x0031, 0x0032, 0x0033, 0x0034, 0x0035, 0x0036, 0x0037, 0x0038, 0x0039,
                ],
            },
            Token {
                token_type: TokenType::Colon,
                data: vec![0x003A],
            },
        ];
        assert(tokenize_all(input), output);
    }

    #[test]
    fn emoji1() {
        let input = "#️⃣".to_string();
        let output = vec![Token {
            token_type: TokenType::Emoji,
            data: vec![0x0023, 0xFE0F, 0x20E3],
        }];
        assert(tokenize_all(input), output);
    }

    #[test]
    fn emoji2() {
        let input = "👨‍👨‍👧‍👧".to_string();
        let output = vec![Token {
            token_type: TokenType::Emoji,
            data: vec![0x1F468, 0x200D, 0x1F468, 0x200D, 0x1F467, 0x200D, 0x1F467],
        }];
        assert(tokenize_all(input), output);
    }

    #[test]
    fn _200d() {
        let input = "\u{200D}".to_string();
        let output = vec![Token {
            token_type: TokenType::Other,
            data: vec![0x200D],
        }];
        assert(tokenize_all(input), output);
    }
}
