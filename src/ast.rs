#[derive(Debug, Clone, PartialEq)]
pub enum Statement {
    CreateTable {
        name: String,
        columns: Vec<ColumnDef>,
    },
    Insert {
        table: String,
        values: Vec<LiteralValue>,
    },
    Select {
        projection: Projection,
        from: String,
        selection: Option<Expression>, // Optional WHERE clause
    },
}

impl Statement {
    pub fn to_tree_string(&self) -> String {
        match self {
            Statement::Select {
                projection,
                from,
                selection,
            } => {
                let mut result = String::new();
                result.push_str("Select\n");

                // 1. Format projections
                let proj_str = match projection {
                    Projection::Star => "*".to_string(),
                    Projection::Columns(cols) => cols.join(", "),
                };
                result.push_str(&format!("├── Projection: [{}]\n", proj_str));

                // 2. Format From (table name)
                let has_selection = selection.is_some();
                let from_marker = if has_selection {
                    "├── "
                } else {
                    "└── "
                };
                result.push_str(&format!("{}From: {}\n", from_marker, from));

                // 3. Format optional Where clause
                if let Some(expr) = selection {
                    result.push_str("└── Where\n");
                    result.push_str(&expr.to_tree_string("    ", true));
                }

                result
            }
            // Fallbacks for statements we haven't implemented yet:
            Statement::CreateTable { name, columns } => {
                let mut result = String::new();
                result.push_str(&format!("CreateTable: {}\n", name));

                let len = columns.len();
                for (i, col) in columns.iter().enumerate() {
                    let is_last = i == len - 1;
                    let marker = if is_last { "└── " } else { "├── " };

                    let type_str = match col.data_type {
                        DataType::Integer => "Integer",
                        DataType::Text => "Text",
                    };
                    result.push_str(&format!("{}Column: {} ({})\n", marker, col.name, type_str));
                }

                result
            }
             Statement::Insert { table, values } => {                                                                                                                                                      
                    let mut result = String::new();                                                                                                                                                           
                    result.push_str(&format!("Insert Into: {}\n", table));                                                                                                                                     
                                                                                                                                                                                                              
                    let len = values.len();                                                                                                                                                                   
                    for (i, val) in values.iter().enumerate() {                                                                                                                                               
                        let is_last = i == len - 1;                                                                                                                                                           
                        let marker = if is_last { "└── " } else { "├── " };                                                                                                                                   
                                                                                                                                                                                                              
                        let val_str = match val {                                                                                                                                                             
                            LiteralValue::Integer(num) => format!("{} (Integer)", num),                                                                                                                       
                            LiteralValue::Text(text) => format!("\"{}\" (Text)", text),                                                                                                                       
                            LiteralValue::Boolean(b) => format!("{} (Boolean)", b),                                                                                                                           
                            LiteralValue::Null => "NULL (Null)".to_string(),                                                                                                                                  
                        };                                                                                                                                                                                    
                        result.push_str(&format!("{}Value: {}\n", marker, val_str));                                                                                                                          
                    }                                                                                                                                                                                         
                                                                                                                                                                                                              
                    result                                                                                                                                                                                    
                }        
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ColumnDef {
    pub name: String,
    pub data_type: DataType,
}

#[derive(Debug, Clone, PartialEq)]
pub enum DataType {
    Integer,
    Text,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Projection {
    Star,                 // SELECT *
    Columns(Vec<String>), // SELECT id, title, completed
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expression {
    Literal(LiteralValue),
    Identifier(String),
    Binary {
        left: Box<Expression>, // Wait, what is Box?
        op: Operator,
        right: Box<Expression>,
    },
}

impl Expression {
    pub fn to_tree_string(&self, indent: &str, is_last: bool) -> String {
        let marker = if is_last { "└── " } else { "├── " };
        let mut result = format!("{}{}", indent, marker);

        // Calculate the indentation for child nodes:
        // If we are the last child, we don't need a vertical line (|) under us.
        let next_indent = format!("{}{}", indent, if is_last { "    " } else { "│   " });

        match self {
            Expression::Identifier(name) => {
                result.push_str(&format!("Identifier: {}\n", name));
            }
            Expression::Literal(val) => {
                result.push_str(&format!("Literal: {:?}\n", val));
            }
            Expression::Binary { left, op, right } => {
                result.push_str(&format!("Binary: {:?}\n", op));
                // Recurse down to left and right children!
                result.push_str(&left.to_tree_string(&next_indent, false));
                result.push_str(&right.to_tree_string(&next_indent, true));
            }
        }
        result
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Operator {
    Equals,
    NotEquals,
    GreaterThan,
    LessThan,
    GreaterThanOrEqual,
    LessThanOrEqual,
    And,
    Or,
}

#[derive(Debug, Clone, PartialEq)]
pub enum LiteralValue {
    Integer(i64),
    Text(String),
    Boolean(bool),
    Null,
}
