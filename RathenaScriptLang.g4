grammar RathenaScriptLang;

compilationUnit
    :   translationUnit EOF
    ;

// The body of a script or of a function, split from its file
scriptBody
    :   compoundStatement EOF
    ;

primaryExpression
    : True
    | False
    | Minus? Number
    | String
    | '-' // it is a special arguments for command, lets see if it can cause weird parse issue
    ;

functionCallExpression
    : Identifier '(' argumentExpressionList? ')'
    | Underscore '(' argumentExpressionList? ')'
    | Callfunc '('? String ( ',' argumentExpressionList)? ')'
    | Callfunc String ( ',' argumentExpressionList)?
    | Callsub '('? Identifier ( ',' argumentExpressionList)? ')'
    | Callsub Identifier ( ',' argumentExpressionList)?
    ;


functionCallExpressionWithoutParentheses
    : Identifier argumentExpressionList
    ;
postfixExpression
    : primaryExpression
    | incrementThenLoad
    | loadThenIncrement
    | '(' conditionalExpression ')'
    | functionCallExpression
    | setExpression
    ;

// Assigns, then gives the variable
setExpression
    : 'set' '(' (functionCallExpression | variable) ',' conditionalExpression ')'
    | '(' variable '=' conditionalExpression ')'
    ;

incrementThenLoad
    : ('++' | '--') variable
    ;
loadThenIncrement
    : variable ('++' | '--')?
    ;

argumentExpressionList
    :   conditionalExpression (',' conditionalExpression)*
    ;

unaryExpression
    :
    postfixExpression
    |   unaryOperator unaryExpression
    ;

unaryOperator
    :   '&' | '*' | Plus | Minus | '~' | '!'
    ;

multiplicativeExpression
    :   unaryExpression (multiplicativeOperator unaryExpression)*
    ;

multiplicativeOperator
    : ('*'|'/'|'%');

additiveExpression
    :   multiplicativeExpression (additiveOperator multiplicativeExpression)*
    ;

additiveOperator
    : (Plus | Minus);

shiftExpression
    :   additiveExpression (shiftOperator additiveExpression)*
    ;

shiftOperator
    : ('<<'|'>>');

relationalExpression
    :   shiftExpression (relationalOperator shiftExpression)*
    ;
relationalOperator
    : ('<'|'>'|'<='|'>=');

equalityExpression
    :   relationalExpression (equalityOperator relationalExpression)*
    ;
equalityOperator
    : ('=='| '!=');

andExpression
    :   equalityExpression ( '&' equalityExpression)*
    ;

exclusiveOrExpression
    :   andExpression ('^' andExpression)*
    ;

inclusiveOrExpression
    :   exclusiveOrExpression ('|' exclusiveOrExpression)*
    ;

logicalAndExpression
    :   inclusiveOrExpression ('&&' inclusiveOrExpression)*
    ;

logicalOrExpression
    :   logicalAndExpression ( '||' logicalAndExpression)*
    ;

conditionalExpression
    :   logicalOrExpression ('?' conditionalExpression ':' conditionalExpression)?
    ;

assignmentExpression
    : (assignmentLeftExpression assignmentOperator)+ conditionalExpression
    |   'set' '('? functionCallExpression ',' conditionalExpression ')'? // only set(getd()) will be allowed by compiler, not any function call
    |   'set' '('? assignmentLeftExpression ',' conditionalExpression ')'?
    |   'setarray' '('? functionCallExpression ',' conditionalExpression (',' argumentExpressionList)? ')'? // only setarray getd() and getelementofarray() will be allowed by compiler, not any function call
    |   'setarray' '('? assignmentLeftExpression ',' conditionalExpression (',' argumentExpressionList)? ')'?
    |   'copyarray' '('? functionCallExpression ',' conditionalExpression ',' argumentExpressionList ')'? // only getd() will be allowed by compiler, not any function call
    |   'copyarray' '('? assignmentLeftExpression ',' conditionalExpression ',' argumentExpressionList ')'?
    ;

assignmentLeftExpression
    : variable;

assignmentOperator
    :   '=' | '*=' | '/=' | '%=' | '+=' | '-=' | '<<=' | '>>=' | '&=' | '^=' | '|='
    ;


constantExpression
    :   conditionalExpression
    ;


statement
    :   compoundStatement
    |   commandStatement ';'
    |   expressionStatement
    |   selectionStatement
    |   iterationStatement
    |   jumpStatement
    |   labeledStatement
    |   ';'
    ;
commandStatement
    : Menu menuOptionText ',' menuLabel  (',' menuOptionText ',' menuLabel)*
    | Close | Close2 | Next;
menuOptionText
    :  conditionalExpression;
menuLabel
    :  (Identifier | '-');
labeledStatement
    : labelName ':';
labelName
    : Identifier;

compoundStatement
    :   '{' blockItemList? '}'
    ;

blockItemList
    :   blockItem+
    ;

blockItem
    :   statement
    |   functionDefinition
    ;

expressionStatement
    : assignmentExpression ';'
    | functionCallExpressionWithoutParentheses ';' // before conditionalExpression: in "f (a) + b;" the argument of f is "(a) + b"
    | conditionalExpression ';'
    | declarationStatement  ';'
    ;

declarationStatement
    : 'declare' variable
    ;

selectionStatement
    :   'if' conditionalExpression statement ('else' statement)?
    |   switchStatement
    ;

switchStatement
	:	'switch' '(' conditionalExpression ')' switchBlock
	;

switchBlock
	:	'{' blockItemList? switchBlockStatementGroup* '}'
	;

switchBlockStatementGroup
	:	switchLabels blockItemList?
	;

switchLabels
	:	switchLabel switchLabel*
	;

switchLabel
	:	'case' constantExpression ':'
	|	'default' ':'
	;

iterationStatement
    :   While conditionalExpression statement
    |   Do statement While conditionalExpression ';'
    |   For '(' forCondition ')' statement
    ;

forCondition
	:  forDeclaration (';' | ',') forStopExpression? ';' forExpression?
	;

forDeclaration
    :  assignmentExpression?
    ;

forStopExpression
    :   assignmentExpression | conditionalExpression
    ;
forExpression
    :   assignmentExpression | conditionalExpression
    ;

jumpStatement
    :   ('goto' Identifier
    |   ('continue'| 'break' | 'end')
    |   'return' conditionalExpression?
    )
    ';'
    ;

translationUnit
    : externalDeclaration+
    ;

externalDeclaration
    : functionDefinition
    | scriptInitialization
    | npcInitialization
    |   ';' // stray ;
    ;

functionDefinition
    :  Function 'script' Identifier compoundStatement
    |  Function Identifier compoundStatement
    |  Function Identifier ';'
    ;
scriptInitialization
    : '-' 'script' scriptName (scriptSprite) (',' (scriptSprite))* ',' compoundStatement
    | scriptLocation ',' scriptXPos ',' scriptYPos ',' scriptDir  'script'  scriptName  (scriptSprite) (',' (scriptSprite))* ',' compoundStatement
    ;
scriptLocation : Identifier;
scriptXPos : Number;
scriptYPos : Number;
scriptDir : Number;
scriptSprite : (Minus? Number | Identifier);

npcInitialization
    : Identifier (',' Number?)+  Identifier  scriptName (Number | Identifier) (',' (Number | Identifier))*
    | scriptLocation ',' scriptXPos ',' scriptYPos ',' scriptDir 'duplicate' '(' scriptName ')' scriptName (scriptSprite) (',' (scriptSprite))*
    | scriptLocation ',' scriptXPos ',' scriptYPos ',' scriptDir 'shop' scriptName scriptSprite ',' (npcShopDiscount ',')? (npcShopItem ':' npcShopPrice) (',' npcShopItem ':' npcShopPrice)*
    ;
scriptName
    : (Identifier | ':' | '#' | Colon | Number)*
    ;
npcShopDiscount
    : Number
    ;
npcShopItem
    : Number
    ;
npcShopPrice
    : Minus? Number
    ;

scope_specifier
  :  '@' | '$' | '$@' | '.' | '.@' | '\'' | '#' | '##';
variable
  : (scope_specifier (variable_name | reserved_name) | variable_name) '$'? ('[' conditionalExpression ']')?
  ;
// Words that name a variable only after a scope specifier, e.g: .@end, .@1
reserved_name
  : Number | If | Else | End | Set | For | While | Do | Goto | Return | Switch | Case | Function | Break
  | Callfunc | Callsub | Eof | Setarray | Copyarray | True | False | Close | Close2 | Script | Declare
  | 'continue' | 'shop' | 'duplicate' | Default;
variable_name
  : (Identifier | Menu | Next);

// Tokens
LeftParen : '(';
RightParen : ')';
LeftBrace : '{';
RightBrace : '}';
LeftBracket : '[';
RightBracket : ']';
Comma : ',';
At : '@';
Colon : ':';
SemiColon : ';';
Percent : '%';
Star : '*';
Tilde : '~';
QuestionMark : '?';
Quote : '\'';
DoubleQuote : '"';
Underscore: '_';
// one or two char token
BitOr : '|';
OrOp : '||';
BitAnd : '&';
AndOp : '&&';
Slash : '/';
SlashStar : '/*';
StarSlash : '*/';
DoubleSlash : '//';
Sharp : '#';
DoubleSharp : '##';
Minus : '-';
DecrementOp : '--';
Plus : '+';
IncrementOp : '++';
Dot : '.';
DotAt : '.@';
Dollar : '$';
DollarAt : '$@';
Bang : '!';
BangEqual : '!=';
Equal : '=';
DoubleEqual : '==';
LeftCaret : '<';
DoubleLeftCaret : '<<';
LeftCaretEqual : '<=';
RightCaret : '>';
DoubleRightCaret : '>>';
RightCaretEqual : '>=';
PlusEqual : '+=';
MinusEqual : '-=';
MultiplyEqual : '*=';
DivideEqual : '/=';
PercentEqual : '%=';

// Keywords
If : 'if';
Else : 'else';
End : 'end';
Set : 'set';
For : 'for';
While : 'while';
Do : 'do';
Goto : 'goto';
Return : 'return';
Switch : 'switch';
Case : 'case';
Default : 'default';
Function : 'function';
Break : 'break';
Callfunc: 'callfunc';
Callsub: 'callsub';
Eof : 'eof';
Setarray: 'setarray';
Copyarray: 'copyarray';
True: 'true';
False: 'false';
// Functions without args
Menu: 'menu';
Close: 'close';
Close2: 'close2';
Next: 'next';
Script: 'script';
Declare: 'declare';

// Literal
// Before Identifier: when both match the same text (e.g: 0xFF), the first rule wins
Number : Digit+ | '0'[xX][0-9a-fA-F]+;
Identifier : Digit* Letter (Letter | Digit)*;

String : '"' ( '\\"' | . )*? '"' ;
fragment Escape : '\\' ( '\'' | '\\' );
fragment Digit : [0-9];
fragment Letter : [A-Za-z_];

Whitespace
    :   [ \t]+
        -> skip
    ;

Newline
    :   (   '\r' '\n'?
        |   '\n'
        )
        -> skip
    ;

BlockComment
    :   '/*' .*? '*/'
        -> skip
    ;

LineComment
    :
        ('//' Newline
    |    '//' ~[\r\n]*
    )
        -> skip
    ;