//! ArcGIS 查询表达式（`IAnnotateLayerProperties::WhereClause`）到 QGIS
//! 表达式的保守翻译器。
//!
//! 只翻译能确定等价的子集：标识符、字符串/数字字面量、比较运算符、
//! `AND`/`OR`/`NOT`、括号、`IS [NOT] NULL`、`LIKE`/`NOT LIKE` 与
//! `IN`/`NOT IN`。函数、`CAST`、日期字面量、算术运算、子查询等一律拒绝。
//!
//! 证据边界：`WhereClause` 是数据源方言（Shapefile/FileGDB 的 SQL 参考）
//! 的原文，MXD 只负责保存字符串，没有 10.1 原生 SQL 解析证据。QGIS 一侧
//! 的属性名、字符串转义与求值语义来自本机 PyQGIS 4.4.1-Auckland 的探测
//! （`temp/probe_qgis_rule_where.py`、`temp/probe_qgis_string_escape.py`，
//! 不提交）；未在 ArcMap 或 QGIS 界面目视验证。

use super::{is_field_name_char, is_xml_char};

/// 递归下降的深度上限；超出后按不可翻译处理，避免深层嵌套耗尽栈。
const MAX_PARSER_DEPTH: usize = 128;

/// 查询条件原文的字节数上限；超出后拒绝，避免畸形长串触发无界分配。
const MAX_WHERE_CLAUSE_BYTES: usize = 16 * 1024;

/// 翻译 `WhereClause` 原文；`Err` 为拒绝原因，调用方据此输出
/// `where-clause-unconverted` 诊断。
pub(super) fn translate(where_clause: &str) -> Result<String, String> {
    if where_clause.len() > MAX_WHERE_CLAUSE_BYTES {
        return Err(format!(
            "查询条件过长（{} 字节，上限 {MAX_WHERE_CLAUSE_BYTES} 字节）",
            where_clause.len()
        ));
    }
    let tokens = tokenize(where_clause)?;
    let expression = Parser::new(tokens).parse()?;
    render(&expression)
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Token {
    Identifier(String),
    String(String),
    Number(String),
    LeftParen,
    RightParen,
    Comma,
    Equal,
    NotEqual,
    NotEqualBang,
    Less,
    Greater,
    LessEqual,
    GreaterEqual,
    And,
    Or,
    Not,
    Is,
    Null,
    Like,
    In,
}

/// QGIS 表达式的保留字；字段名与这些词冲突时拒绝，避免写出含义不明的
/// 引用。这里只列出与已翻译子集相邻的常用关键字，宁可多拒绝也不猜测。
const QGIS_KEYWORDS: &[&str] = &[
    "AND",
    "OR",
    "NOT",
    "IS",
    "NULL",
    "IN",
    "LIKE",
    "BETWEEN",
    "CASE",
    "WHEN",
    "THEN",
    "ELSE",
    "END",
    "ESCAPE",
    "CAST",
    "TRUE",
    "FALSE",
    "DIV",
    "MOD",
    "REGEXP",
    "SIMILAR",
    "INTERVAL",
    "COLLATE",
    "ASC",
    "DESC",
    "ORDER",
    "LIMIT",
    "GROUP",
    "BY",
    "SELECT",
    "FROM",
    "WHERE",
    "AS",
    "DISTINCT",
    "ALL",
    "ANY",
    "SOME",
    "EXISTS",
    "UNION",
    "EXCEPT",
    "INTERSECT",
    "ILIKE",
    "RLIKE",
    "GLOB",
    "MATCH",
    "ISNULL",
    "NOTNULL",
    "CURRENT_DATE",
    "CURRENT_TIME",
    "CURRENT_TIMESTAMP",
    "JOIN",
    "ON",
    "USING",
    "LEFT",
    "RIGHT",
    "INNER",
    "OUTER",
    "CROSS",
    "FULL",
    "NATURAL",
    "WITH",
    "OVER",
    "PARTITION",
    "FILTER",
    "NULLS",
    "FIRST",
    "LAST",
];

fn is_qgis_keyword(name: &str) -> bool {
    let upper = name.to_ascii_uppercase();
    QGIS_KEYWORDS.contains(&upper.as_str())
}

fn tokenize(input: &str) -> Result<Vec<Token>, String> {
    let chars: Vec<char> = input.chars().collect();
    let mut tokens = Vec::new();
    let mut position = 0;
    while position < chars.len() {
        let c = chars[position];
        match c {
            ' ' | '\t' | '\n' | '\r' => position += 1,
            '(' => {
                tokens.push(Token::LeftParen);
                position += 1;
            }
            ')' => {
                tokens.push(Token::RightParen);
                position += 1;
            }
            ',' => {
                tokens.push(Token::Comma);
                position += 1;
            }
            '=' => {
                tokens.push(Token::Equal);
                position += 1;
            }
            '<' => {
                if chars.get(position + 1) == Some(&'>') {
                    tokens.push(Token::NotEqual);
                    position += 2;
                } else if chars.get(position + 1) == Some(&'=') {
                    tokens.push(Token::LessEqual);
                    position += 2;
                } else {
                    tokens.push(Token::Less);
                    position += 1;
                }
            }
            '>' => {
                if chars.get(position + 1) == Some(&'=') {
                    tokens.push(Token::GreaterEqual);
                    position += 2;
                } else {
                    tokens.push(Token::Greater);
                    position += 1;
                }
            }
            '!' => {
                if chars.get(position + 1) == Some(&'=') {
                    tokens.push(Token::NotEqualBang);
                    position += 2;
                } else {
                    return Err("不支持的运算符 !".to_owned());
                }
            }
            '\'' => {
                let (value, next) = scan_string(&chars, position)?;
                tokens.push(Token::String(value));
                position = next;
            }
            '[' => {
                let (name, next) = scan_bracketed_identifier(&chars, position)?;
                tokens.push(Token::Identifier(name));
                position = next;
            }
            '"' => {
                let (name, next) = scan_quoted_identifier(&chars, position)?;
                tokens.push(Token::Identifier(name));
                position = next;
            }
            '+' | '-' => {
                if number_starts_at(&chars, position + 1) {
                    let (text, next) = scan_number(&chars, position)?;
                    tokens.push(Token::Number(text));
                    position = next;
                } else {
                    return Err(format!("不支持的运算符 {c}"));
                }
            }
            '0'..='9' => {
                let (text, next) = scan_number(&chars, position)?;
                tokens.push(Token::Number(text));
                position = next;
            }
            '.' if number_starts_at(&chars, position) => {
                let (text, next) = scan_number(&chars, position)?;
                tokens.push(Token::Number(text));
                position = next;
            }
            _ if is_field_name_char(c) => {
                let start = position;
                while position < chars.len() && is_field_name_char(chars[position]) {
                    position += 1;
                }
                let name: String = chars[start..position].iter().collect();
                tokens.push(match name.to_ascii_uppercase().as_str() {
                    "AND" => Token::And,
                    "OR" => Token::Or,
                    "NOT" => Token::Not,
                    "IS" => Token::Is,
                    "NULL" => Token::Null,
                    "LIKE" => Token::Like,
                    "IN" => Token::In,
                    _ => {
                        if is_qgis_keyword(&name) {
                            return Err(format!("字段名 {name:?} 与 QGIS 关键字冲突"));
                        }
                        Token::Identifier(name)
                    }
                });
            }
            _ => {
                return Err(format!("不支持的字符 U+{:04X}", c as u32));
            }
        }
    }
    Ok(tokens)
}

/// `+`/`-` 之后是否能开始一个数字（`1` 或 `.5`）。
fn number_starts_at(chars: &[char], position: usize) -> bool {
    match chars.get(position) {
        Some('0'..='9') => true,
        Some('.') => matches!(chars.get(position + 1), Some('0'..='9')),
        _ => false,
    }
}

/// 扫描数字字面量；只接受有限值，且数字后不得紧邻标识符字符。
fn scan_number(chars: &[char], start: usize) -> Result<(String, usize), String> {
    let mut position = start;
    let mut text = String::new();
    if matches!(chars.get(position), Some('+') | Some('-')) {
        text.push(chars[position]);
        position += 1;
    }
    let mut seen_digit = false;
    while matches!(chars.get(position), Some('0'..='9')) {
        text.push(chars[position]);
        seen_digit = true;
        position += 1;
    }
    if chars.get(position) == Some(&'.') {
        text.push('.');
        position += 1;
        let mut fraction_digit = false;
        while matches!(chars.get(position), Some('0'..='9')) {
            text.push(chars[position]);
            seen_digit = true;
            fraction_digit = true;
            position += 1;
        }
        if !fraction_digit {
            return Err("小数字面量没有数字".to_owned());
        }
    }
    if !seen_digit {
        return Err("数字字面量没有数字".to_owned());
    }
    if matches!(chars.get(position), Some('e') | Some('E')) {
        text.push(chars[position]);
        position += 1;
        if matches!(chars.get(position), Some('+') | Some('-')) {
            text.push(chars[position]);
            position += 1;
        }
        let mut exponent_digit = false;
        while matches!(chars.get(position), Some('0'..='9')) {
            text.push(chars[position]);
            exponent_digit = true;
            position += 1;
        }
        if !exponent_digit {
            return Err("数字字面量的指数没有数字".to_owned());
        }
    }
    if matches!(chars.get(position), Some(c) if is_field_name_char(*c)) {
        return Err("数字字面量后紧邻标识符字符".to_owned());
    }
    match text.parse::<f64>() {
        Ok(value) if value.is_finite() => Ok((text, position)),
        _ => Err("数字字面量不是有限数值".to_owned()),
    }
}

/// 扫描单引号字符串；`''` 转义为单引号，其余字符原样保留。
fn scan_string(chars: &[char], start: usize) -> Result<(String, usize), String> {
    let mut position = start + 1;
    let mut value = String::new();
    loop {
        let Some(&c) = chars.get(position) else {
            return Err("字符串字面量未闭合".to_owned());
        };
        if c == '\'' {
            if chars.get(position + 1) == Some(&'\'') {
                value.push('\'');
                position += 2;
            } else {
                return Ok((value, position + 1));
            }
        } else {
            if !is_xml_char(c) {
                return Err(format!("字符串含 XML 1.0 不允许的字符 U+{:04X}", c as u32));
            }
            value.push(c);
            position += 1;
        }
    }
}

/// 扫描 `[FIELD]`；空名、非法字符与关键字冲突都拒绝。
fn scan_bracketed_identifier(chars: &[char], start: usize) -> Result<(String, usize), String> {
    let mut position = start + 1;
    let mut name = String::new();
    while position < chars.len() && chars[position] != ']' {
        name.push(chars[position]);
        position += 1;
    }
    if position >= chars.len() {
        return Err("方括号字段名未闭合".to_owned());
    }
    validate_identifier(&name)?;
    Ok((name, position + 1))
}

/// 扫描 `"FIELD"`；`""` 转义与空名都拒绝。
fn scan_quoted_identifier(chars: &[char], start: usize) -> Result<(String, usize), String> {
    let mut position = start + 1;
    let mut name = String::new();
    while position < chars.len() && chars[position] != '"' {
        name.push(chars[position]);
        position += 1;
    }
    if position >= chars.len() {
        return Err("双引号字段名未闭合".to_owned());
    }
    if chars.get(position + 1) == Some(&'"') {
        return Err("双引号字段名中的引号转义未支持".to_owned());
    }
    validate_identifier(&name)?;
    Ok((name, position + 1))
}

fn validate_identifier(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err("字段名为空".to_owned());
    }
    if !name.chars().all(is_field_name_char) {
        return Err("字段名含 QGIS 不允许的字符".to_owned());
    }
    if is_qgis_keyword(name) {
        return Err(format!("字段名 {name:?} 与 QGIS 关键字冲突"));
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq)]
enum Value {
    Field(String),
    String(String),
    Number(String),
}

impl Value {
    fn kind(&self) -> ValueKind {
        match self {
            Value::Field(_) => ValueKind::Field,
            Value::String(_) => ValueKind::String,
            Value::Number(_) => ValueKind::Number,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ValueKind {
    Field,
    String,
    Number,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Comparison {
    Equal,
    NotEqual,
    NotEqualBang,
    Less,
    Greater,
    LessEqual,
    GreaterEqual,
}

impl Comparison {
    fn as_str(self) -> &'static str {
        match self {
            Comparison::Equal => "=",
            Comparison::NotEqual => "<>",
            Comparison::NotEqualBang => "!=",
            Comparison::Less => "<",
            Comparison::Greater => ">",
            Comparison::LessEqual => "<=",
            Comparison::GreaterEqual => ">=",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Expr {
    Value(Value),
    Or(Box<Expr>, Box<Expr>),
    And(Box<Expr>, Box<Expr>),
    Not(Box<Expr>),
    Comparison {
        op: Comparison,
        left: Value,
        right: Value,
    },
    IsNull {
        operand: Value,
        negated: bool,
    },
    Like {
        operand: Value,
        pattern: String,
        negated: bool,
    },
    In {
        operand: Value,
        values: Vec<Value>,
        negated: bool,
    },
}

impl Expr {
    fn into_value(self) -> Result<Value, String> {
        match self {
            Expr::Value(value) => Ok(value),
            _ => Err("操作数不是字段或字面量".to_owned()),
        }
    }
}

struct Parser {
    tokens: Vec<Token>,
    position: usize,
    depth: usize,
}

impl Parser {
    fn new(tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            position: 0,
            depth: 0,
        }
    }

    fn parse(mut self) -> Result<Expr, String> {
        let expression = self.parse_or()?;
        if self.position != self.tokens.len() {
            return Err(format!("多余的记号 {:?}", self.tokens[self.position]));
        }
        Ok(expression)
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.position)
    }

    fn eat(&mut self, token: Token) -> bool {
        if self.peek() == Some(&token) {
            self.position += 1;
            true
        } else {
            false
        }
    }

    fn expect(&mut self, token: Token) -> Result<(), String> {
        if self.eat(token.clone()) {
            Ok(())
        } else {
            Err(format!("缺少 {:?}，实际为 {:?}", token, self.peek()))
        }
    }

    fn parse_or(&mut self) -> Result<Expr, String> {
        self.enter()?;
        let result = self.parse_or_inner();
        self.depth -= 1;
        result
    }

    fn parse_or_inner(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_and()?;
        while self.eat(Token::Or) {
            let right = self.parse_and()?;
            left = Expr::Or(Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn parse_and(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_not()?;
        while self.eat(Token::And) {
            let right = self.parse_not()?;
            left = Expr::And(Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn parse_not(&mut self) -> Result<Expr, String> {
        self.enter()?;
        let result = self.parse_not_inner();
        self.depth -= 1;
        result
    }

    fn parse_not_inner(&mut self) -> Result<Expr, String> {
        if self.eat(Token::Not) {
            let operand = self.parse_not()?;
            if matches!(operand, Expr::Value(_)) {
                return Err("NOT 的操作数不是布尔表达式".to_owned());
            }
            Ok(Expr::Not(Box::new(operand)))
        } else {
            self.parse_predicate()
        }
    }

    fn enter(&mut self) -> Result<(), String> {
        self.depth += 1;
        if self.depth > MAX_PARSER_DEPTH {
            self.depth -= 1;
            return Err("表达式嵌套过深".to_owned());
        }
        Ok(())
    }

    fn parse_predicate(&mut self) -> Result<Expr, String> {
        let left = self.parse_primary()?;
        if let Some(op) = self.parse_comparison()? {
            let right = self.parse_primary()?;
            let left = left.into_value()?;
            let right = right.into_value()?;
            check_literal_pair(&left, &right)?;
            return Ok(Expr::Comparison { op, left, right });
        }
        if self.eat(Token::Is) {
            let negated = self.eat(Token::Not);
            self.expect(Token::Null)?;
            let operand = left.into_value()?;
            return Ok(Expr::IsNull { operand, negated });
        }
        let negated = self.eat(Token::Not);
        if self.eat(Token::Like) {
            let operand = left.into_value()?;
            if matches!(operand, Value::Number(_)) {
                return Err("LIKE 的操作数不是字符串".to_owned());
            }
            let Value::String(pattern) = self.parse_literal()? else {
                return Err("LIKE 的模式必须是字符串字面量".to_owned());
            };
            if pattern.contains('\\') {
                return Err("LIKE 模式含反斜杠，数据源与 QGIS 的转义语义未确认".to_owned());
            }
            if pattern.contains('*') || pattern.contains('?') {
                return Err("LIKE 模式含 * 或 ?，个人地理数据库通配符与 QGIS 语义不一致".to_owned());
            }
            return Ok(Expr::Like {
                operand,
                pattern,
                negated,
            });
        }
        if self.eat(Token::In) {
            let operand = left.into_value()?;
            let values = self.parse_in_list()?;
            check_in_values(&operand, &values)?;
            return Ok(Expr::In {
                operand,
                values,
                negated,
            });
        }
        if negated {
            return Err("NOT 后缺少 LIKE 或 IN".to_owned());
        }
        match left {
            Expr::Value(_) => Err("字段或字面量不能单独作为过滤条件".to_owned()),
            boolean => Ok(boolean),
        }
    }

    fn parse_comparison(&mut self) -> Result<Option<Comparison>, String> {
        let op = match self.peek() {
            Some(Token::Equal) => Comparison::Equal,
            Some(Token::NotEqual) => Comparison::NotEqual,
            Some(Token::NotEqualBang) => Comparison::NotEqualBang,
            Some(Token::Less) => Comparison::Less,
            Some(Token::Greater) => Comparison::Greater,
            Some(Token::LessEqual) => Comparison::LessEqual,
            Some(Token::GreaterEqual) => Comparison::GreaterEqual,
            _ => return Ok(None),
        };
        self.position += 1;
        Ok(Some(op))
    }

    fn parse_primary(&mut self) -> Result<Expr, String> {
        match self.peek() {
            Some(Token::LeftParen) => {
                self.position += 1;
                let expression = self.parse_or()?;
                self.expect(Token::RightParen)?;
                Ok(expression)
            }
            Some(Token::Identifier(name)) => {
                let name = name.clone();
                self.position += 1;
                Ok(Expr::Value(Value::Field(name)))
            }
            Some(Token::String(value)) => {
                let value = value.clone();
                self.position += 1;
                Ok(Expr::Value(Value::String(value)))
            }
            Some(Token::Number(text)) => {
                let text = text.clone();
                self.position += 1;
                Ok(Expr::Value(Value::Number(text)))
            }
            Some(Token::Null) => Err("NULL 只能用于 IS NULL".to_owned()),
            _ => Err(format!("缺少操作数，实际为 {:?}", self.peek())),
        }
    }

    fn parse_literal(&mut self) -> Result<Value, String> {
        match self.peek() {
            Some(Token::String(value)) => {
                let value = value.clone();
                self.position += 1;
                Ok(Value::String(value))
            }
            Some(Token::Number(text)) => {
                let text = text.clone();
                self.position += 1;
                Ok(Value::Number(text))
            }
            _ => Err("只接受字符串或数字字面量".to_owned()),
        }
    }

    fn parse_in_list(&mut self) -> Result<Vec<Value>, String> {
        self.expect(Token::LeftParen)?;
        let mut values = Vec::new();
        loop {
            values.push(self.parse_literal()?);
            if self.eat(Token::Comma) {
                continue;
            }
            break;
        }
        self.expect(Token::RightParen)?;
        Ok(values)
    }
}

/// 两个字面量类型不同（字符串对数字）时拒绝；字段类型未知，不在此判断。
fn check_literal_pair(left: &Value, right: &Value) -> Result<(), String> {
    if matches!(
        (left.kind(), right.kind()),
        (ValueKind::String, ValueKind::Number) | (ValueKind::Number, ValueKind::String)
    ) {
        return Err("字符串与数字字面量不能直接比较".to_owned());
    }
    Ok(())
}

/// `IN` 列表必须同为字符串或同为数字；操作数是字面量时还必须与列表同型。
fn check_in_values(operand: &Value, values: &[Value]) -> Result<(), String> {
    let first = values[0].kind();
    if values.iter().any(|value| value.kind() != first) {
        return Err("IN 列表不能混用字符串与数字".to_owned());
    }
    if let ValueKind::Field = operand.kind() {
        return Ok(());
    }
    if operand.kind() != first {
        return Err("IN 操作数与列表字面量类型不一致".to_owned());
    }
    Ok(())
}

const PRECEDENCE_OR: u8 = 1;
const PRECEDENCE_AND: u8 = 2;
const PRECEDENCE_PREDICATE: u8 = 4;

fn render(expression: &Expr) -> Result<String, String> {
    Ok(render_expression(expression, 0))
}

fn render_expression(expression: &Expr, parent: u8) -> String {
    match expression {
        Expr::Value(value) => render_value(value),
        Expr::Or(left, right) => {
            let text = format!(
                "{} OR {}",
                render_expression(left, PRECEDENCE_OR),
                render_expression(right, PRECEDENCE_OR)
            );
            wrap_if(parent > PRECEDENCE_OR, text)
        }
        Expr::And(left, right) => {
            let text = format!(
                "{} AND {}",
                render_expression(left, PRECEDENCE_AND),
                render_expression(right, PRECEDENCE_AND)
            );
            wrap_if(parent > PRECEDENCE_AND, text)
        }
        Expr::Not(operand) => {
            format!("NOT ({})", render_expression(operand, 0))
        }
        Expr::Comparison { op, left, right } => {
            let text = format!(
                "{} {} {}",
                render_value(left),
                op.as_str(),
                render_value(right)
            );
            wrap_if(parent > PRECEDENCE_PREDICATE, text)
        }
        Expr::IsNull { operand, negated } => {
            let text = format!(
                "{} IS {}NULL",
                render_value(operand),
                if *negated { "NOT " } else { "" }
            );
            wrap_if(parent > PRECEDENCE_PREDICATE, text)
        }
        Expr::Like {
            operand,
            pattern,
            negated,
        } => {
            let text = format!(
                "{} {}LIKE {}",
                render_value(operand),
                if *negated { "NOT " } else { "" },
                render_string(pattern)
            );
            wrap_if(parent > PRECEDENCE_PREDICATE, text)
        }
        Expr::In {
            operand,
            values,
            negated,
        } => {
            let list = values
                .iter()
                .map(render_value)
                .collect::<Vec<_>>()
                .join(", ");
            let text = format!(
                "{} {}IN ({})",
                render_value(operand),
                if *negated { "NOT " } else { "" },
                list
            );
            wrap_if(parent > PRECEDENCE_PREDICATE, text)
        }
    }
}

fn wrap_if(parenthesize: bool, text: String) -> String {
    if parenthesize {
        format!("({text})")
    } else {
        text
    }
}

fn render_value(value: &Value) -> String {
    match value {
        Value::Field(name) => format!("\"{name}\""),
        Value::String(value) => render_string(value),
        Value::Number(text) => text.clone(),
    }
}

/// QGIS 表达式字符串用单引号，`''` 转义单引号；反斜杠是转义字符，
/// 因此源字符串中的每个反斜杠都写成 `\\`。
fn render_string(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('\'');
    for c in value.chars() {
        match c {
            '\'' => out.push_str("''"),
            '\\' => out.push_str("\\\\"),
            c => out.push(c),
        }
    }
    out.push('\'');
    out
}

#[cfg(test)]
mod tests {
    use super::translate;

    fn ok(input: &str) -> String {
        translate(input).unwrap_or_else(|error| panic!("{input:?}: {error}"))
    }

    fn rejected(input: &str) {
        assert!(
            translate(input).is_err(),
            "{input:?} 应被拒绝，实际为 {:?}",
            translate(input)
        );
    }

    #[test]
    fn identifiers_are_quoted() {
        assert_eq!(ok("[name] = 'x'"), "\"name\" = 'x'");
        assert_eq!(ok("\"name\" = 'x'"), "\"name\" = 'x'");
        assert_eq!(ok("name = 'x'"), "\"name\" = 'x'");
        assert_eq!(ok("[名称_1] = 'x'"), "\"名称_1\" = 'x'");
        assert_eq!(ok("[A] <> 1"), "\"A\" <> 1");
        assert_eq!(ok("[A] != 1"), "\"A\" != 1");
        assert_eq!(ok("[A] >= 1"), "\"A\" >= 1");
        assert_eq!(ok("[A] <= 1"), "\"A\" <= 1");
    }

    #[test]
    fn string_number_and_operator_subset() {
        assert_eq!(ok("[A] = 'O''Neil'"), "\"A\" = 'O''Neil'");
        assert_eq!(ok("[A] = 'C:\\temp\\'"), "\"A\" = 'C:\\\\temp\\\\'");
        assert_eq!(ok("[A] = -1.5e-3"), "\"A\" = -1.5e-3");
        assert_eq!(ok("[A] = +1"), "\"A\" = +1");
        assert_eq!(ok("[A] = .5"), "\"A\" = .5");
        assert_eq!(ok("[A] > 1 AND [B] < 2"), "\"A\" > 1 AND \"B\" < 2");
        assert_eq!(
            ok("[A] = 1 OR [B] = 2 AND [C] = 3"),
            "\"A\" = 1 OR \"B\" = 2 AND \"C\" = 3"
        );
        assert_eq!(
            ok("[A] = 1 AND ([B] = 2 OR [C] = 3)"),
            "\"A\" = 1 AND (\"B\" = 2 OR \"C\" = 3)"
        );
        assert_eq!(ok("NOT [A] = 1"), "NOT (\"A\" = 1)");
        assert_eq!(
            ok("NOT ([A] = 1 AND [B] = 2)"),
            "NOT (\"A\" = 1 AND \"B\" = 2)"
        );
    }

    #[test]
    fn null_like_and_in_subset() {
        assert_eq!(ok("[A] IS NULL"), "\"A\" IS NULL");
        assert_eq!(ok("[A] IS NOT NULL"), "\"A\" IS NOT NULL");
        assert_eq!(ok("[A] LIKE 'x%'"), "\"A\" LIKE 'x%'");
        assert_eq!(ok("[A] NOT LIKE 'x%'"), "\"A\" NOT LIKE 'x%'");
        assert_eq!(ok("[A] IN (1, 2, 3)"), "\"A\" IN (1, 2, 3)");
        assert_eq!(ok("[A] NOT IN ('a', 'b')"), "\"A\" NOT IN ('a', 'b')");
        assert_eq!(ok("[A] IN ('O''Neil')"), "\"A\" IN ('O''Neil')");
    }

    #[test]
    fn keywords_are_case_insensitive() {
        assert_eq!(ok("[A] = 1 and [B] = 2"), "\"A\" = 1 AND \"B\" = 2");
        assert_eq!(ok("[A] = 1 Or [B] = 2"), "\"A\" = 1 OR \"B\" = 2");
        assert_eq!(ok("not [A] = 1"), "NOT (\"A\" = 1)");
        assert_eq!(ok("[A] is not null"), "\"A\" IS NOT NULL");
    }

    #[test]
    fn rejects_unsupported_dialect() {
        for input in [
            "",
            "   ",
            "UPPER([A]) = 'X'",
            "CAST([A] AS INT) = 1",
            "DATE '2020-01-01'",
            "#2020-01-01#",
            "[A] BETWEEN 1 AND 2",
            "[A] + 1 = 2",
            "[A] = NULL",
            "NULL IS NULL",
            "[A] IN ()",
            "[A] IN (SELECT [B] FROM [T])",
            "[A] = 1;",
            "[A.B] = 1",
            "[] = 1",
            "\"A B\" = 1",
            "[AND] = 1",
            "[A] = 'x",
            "[A] = 1.",
            "[A] = 1abc",
            "[A] = 0x10",
            "[A] IN (1, 'x')",
            "[A] LIKE 1",
            "[A] LIKE [B]",
            "[A] = [B] + 1",
            "NOT [A]",
            r"[A] LIKE 'x\%'",
            "[A] = 1 AND",
            "AND [A] = 1",
            "[A] = 1 [B] = 2",
            "[A] = 1 AND OR [B] = 2",
            "[A] = 1e999",
            "[A] = 1e",
        ] {
            rejected(input);
        }
    }

    #[test]
    fn rejects_xml_invalid_string_characters() {
        rejected("[A] = 'a\u{1}b'");
        rejected("[A] = 'a\u{0}b'");
    }

    #[test]
    fn rejects_keyword_named_fields_even_when_quoted() {
        rejected("[ORDER] = 1");
        rejected("\"BETWEEN\" = 1");
    }

    #[test]
    fn rejects_excessive_nesting() {
        let mut nested = String::from("[A] = 1");
        for _ in 0..200 {
            nested = format!("({nested})");
        }
        rejected(&nested);

        let mut negated = String::from("[A] = 1");
        for _ in 0..200 {
            negated = format!("NOT {negated}");
        }
        rejected(&negated);
    }
}
