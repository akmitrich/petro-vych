#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Operator {
    Add,
    Subtract,
    Multiply,
    Divide,
}

#[derive(Debug, PartialEq, Clone)]
pub enum Expression {
    Number(String),
    BinaryOp(Box<Expression>, Operator, Box<Expression>),
    Parenthesized(Box<Expression>),
    Sqrt(Box<Expression>),
}

use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{digit1, space0},
    combinator::{map, opt, recognize},
    multi::fold_many0,
    sequence::{delimited, pair},
};

fn term(input: &str) -> IResult<&str, Expression> {
    let (input, initial_factor) = factor(input)?;
    fold_many0(
        pair(delimited(space0, alt((tag("*"), tag("/"))), space0), factor),
        move || initial_factor.clone(), // Clone to allow initial_factor to be moved into closure
        |acc, (op, next_factor)| {
            let operator = if op == "*" {
                Operator::Multiply
            } else {
                Operator::Divide
            };
            Expression::BinaryOp(Box::new(acc), operator, Box::new(next_factor))
        },
    )
    .parse(input)
}

fn parse_number(input: &str) -> IResult<&str, String> {
    let (input, num_str) = recognize(pair(
        pair(opt(tag("-")), digit1),
        opt(pair(tag("."), digit1)),
    ))
    .parse(input)?;
    Ok((input, num_str.to_owned()))
}

fn parse_sqrt(input: &str) -> IResult<&str, Expression> {
    let (rest, (_, expr)) =
        pair(tag("sqrt"), delimited(tag("("), expression, tag(")"))).parse(input)?;
    Ok((rest, Expression::Sqrt(Box::new(expr))))
}

fn factor(input: &str) -> IResult<&str, Expression> {
    alt((
        map(parse_number, Expression::Number),
        parse_sqrt,
        delimited(
            tag("("),
            expression, // Recursive call for parenthesized expressions
            tag(")"),
        ),
    ))
    .parse(input)
}

pub fn expression(input: &str) -> IResult<&str, Expression> {
    let (input, initial_term) = term(input)?;
    fold_many0(
        pair(delimited(space0, alt((tag("+"), tag("-"))), space0), term),
        move || initial_term.clone(),
        |acc, (op, next_term)| {
            let operator = if op == "+" {
                Operator::Add
            } else {
                Operator::Subtract
            };
            Expression::BinaryOp(Box::new(acc), operator, Box::new(next_term))
        },
    )
    .parse(input)
}
