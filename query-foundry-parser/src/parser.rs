use crate::tokenizer::{Token, Keyword};
use crate::{ColumnRef, DataType, Expr, LogicalPlan, LogicalOpType, Schema, Statistics};

#[derive(Debug)]
pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    pub fn parse(&mut self) -> Result<LogicalPlan, String> {
        self.parse_select()
    }

    fn current(&self) -> &Token {
        if self.pos < self.tokens.len() {
            &self.tokens[self.pos]
        } else {
            &Token::EOF
        }
    }

    fn advance(&mut self) -> Token {
        let token = self.current().clone();
        if self.pos < self.tokens.len() - 1 {
            self.pos += 1;
        }
        token
    }

    fn expect(&mut self, expected: Token) -> Result<(), String> {
        let current = self.advance();
        if current == expected {
            Ok(())
        } else {
            Err(format!("Attendu {:?}, trouvé {:?}", expected, current))
        }
    }

    fn expect_keyword(&mut self, kw: Keyword) -> Result<(), String> {
        let current = self.advance();
        if let Token::Keyword(k) = current {
            if k == kw {
                Ok(())
            } else {
                Err(format!("Attendu le mot-clé {:?}, trouvé {:?}", kw, k))
            }
        } else {
            Err(format!("Attendu le mot-clé {:?}, trouvé {:?}", kw, current))
        }
    }

    fn parse_select(&mut self) -> Result<LogicalPlan, String> {
        self.expect_keyword(Keyword::Select)?;
        self.parse_select_inner()
    }

    fn parse_select_inner(&mut self) -> Result<LogicalPlan, String> {
        let projection = self.parse_select_list()?;
        self.expect_keyword(Keyword::From)?;
        let mut plan = self.parse_table_ref()?;

        if self.check_keyword(Keyword::Where) {
            self.advance();
            let predicate = self.parse_expression()?;
            plan = LogicalPlan::new(
                LogicalOpType::Filter,
                Schema::new(vec![]),
                Statistics::default(),
                vec![Arc::new(plan)],
            );
        }

        if self.check_keyword(Keyword::Group) {
            self.advance();
            self.expect_keyword(Keyword::By)?;
            let group_exprs = self.parse_expression_list()?;
            let has_aggregate = projection.iter().any(|e| self.expr_has_aggregate(e));
            if has_aggregate {
                let agg_schema = Schema::new(vec![]);
                let agg_stats = Statistics::default();
                let agg_children = vec![Arc::new(plan)];
                plan = LogicalPlan::new(
                    LogicalOpType::Aggregate,
                    agg_schema,
                    agg_stats,
                    agg_children,
                );
            }
        }

        if self.check_keyword(Keyword::Order) {
            self.advance();
            self.expect_keyword(Keyword::By)?;
            let sort_exprs = self.parse_sort_list()?;
            plan = LogicalPlan::new(
                LogicalOpType::Sort,
                Schema::new(vec![]),
                Statistics::default(),
                vec![Arc::new(plan)],
            );
        }

        if self.check_keyword(Keyword::Limit) {
            self.advance();
            let _limit = self.parse_numeric_literal()?;
            plan = LogicalPlan::new(
                LogicalOpType::Limit,
                Schema::new(vec![]),
                Statistics::default(),
                vec![Arc::new(plan)],
            );
        }

        let final_schema = projection.iter().map(|e| self.infer_column_type(e)).collect();
        Ok(LogicalPlan::new(
            LogicalOpType::Project,
            Schema::new(final_schema),
            Statistics::default(),
            vec![Arc::new(plan)],
        ))
    }

    fn parse_select_list(&mut self) -> Result<Vec<ColumnRef>, String> {
        self.parse_expression_list()
    }

    fn parse_expression_list(&mut self) -> Result<Vec<ColumnRef>, String> {
        let mut exprs = Vec::new();
        loop {
            let first = self.parse_expression()?;
            exprs.push(first);
            if !self.check_token(Token::Comma) {
                break;
            }
            self.advance();
        }
        Ok(exprs)
    }

    fn parse_sort_list
