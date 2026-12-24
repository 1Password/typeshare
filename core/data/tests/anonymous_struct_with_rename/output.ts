export type AnonymousStructWithRename = 
	| { type: "list", content: {
	list: string[];
}}
	| { type: "longFieldNames", content: {
	some_long_field_name: string;
	and: boolean;
	but_one_more: string[];
}}
	| { type: "kebabCase", content: {
	anotherList: string[];
	camelCaseStringField: string;
	"something-else": boolean;
}};

