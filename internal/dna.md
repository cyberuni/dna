# Datum Network Architecture

Datum Network Architecture is a methodology that specify how do each data (datum) connects to each other to describe the information in a flexible manner.

Each datum contains information about itself, but nothing more. This includes


Problems to solve

* Scope / Context
* Viewpoint as separate datum or not
* Induce Type

What creates uniqueness:

* Name
* Type
* Context

** Only User will know what is unique to them.

requireJS defines uniqueness by the user. User can name the modules however they want. They identify them according to certain mapping (directory structure and config).

namespace is pure hierarchical why to create uniqueness. But It will break down as namespace get bigger and user have to manage more namespace with classes of the same name. It is still confusing to the user and it is troublesome for the user to identify uniquess with the namespace.

I.e.:

* Let the user defined what he is including to his datum.


## Datum
Each datum contains information about itself and nothing more. Anything that are related to other datums of interested about be resides within a `Relation`.

Example of `Datum`:

`Harry Potter` is a `Fantasy Novel`

````
{
	_id: 1,
	name: "Harry Potter",
	type: 3,
}


{
	_id: 3,
	name: "Fantasy Novel",
	// type: {"Novel category"}
}
````

`Harry Potter and the sorcerer's stone` is a `book`

````
{
	_id: 2,
	name: "Harry Potter and the sorcerer's stone",
	type: 4
}
{
	_id: 4,
	name: "book",
}
````

* `Harry Potter and the sorcerer's stone` is `a book of` the `Harry Potter` `series`

* The `Harry Potter` `Fantasy Novel` `series` `has` `Harry Potter and the sorcerer's stone`.

````
{
	_id: 6,
	relations; [
		{_id: 5, viewPointId: XYZ, anchors: [{_id: 1}, {_id: 2}]}
	],
	// content: "(2) is the first book of (1)."
}

{
	_id: 5,
	viewPoints: [
		{
			_id: XYZ,
			viewPointType: {_id: 3, name: "series"},
			name: "has",
			anchors: [{_id: 4, name: "book"}]
		},
		{
			_id: ABC,
			viewPointType: 4,
			name: "a book of"
			anchors: [{_id: 3, "Series"}]
		}		
	],
	// datumType: viewPoint/Relation
}

````


````
{
	_id: 7,
	relations: [
		{_id: 8, viewPoint: 2, anchors: [{_id: 9}]
	]
}

{
	_id: 8,
	viewPoints: [
		{
			_id: v1,
			viewPointType: 4,
			name: "publish",
			anchors: [
				{_id: 10, name: "publish date"}
			]
		}
	]
}

{
	_id: 9,
	name: "September 8, 1999",
	type: 10
}

{
	_id: 10,
	name: "Date"
}
````

## Group and Context
Group is a way to organizes datums, think about group as Tag, Section, Section Group, Notebook etc.
Group itself is a datum and user can use it as datum just like any other datums.

Context is still needed beside group as group might only describe a subset of datums. One option is to have Context as an unordered group to contain everything. A question need to be solved as that if that is the case, what is the difference or can context work as an indexing machenism. Current idea is to have context as the acccess control unit.

In summary, there are two ways to implement context:

1. The context datum contain a list of all datums it contains (essentially an unordered group). This make it much like an indexing entity.
2. Each datum have `_contexts` property to store the context(s) it resides in. This way you don't have to write a "join" query to search for datums within any context.

````
{
	_id: ...
	_asGroup : {
		groupType: "Ordered|Tree|unordered",
		entries: [entriesId|[entriesId]]
	}
}
````


	]
	targetTypes: ["Living Organism", "Male", "Female", "Location", "Time"], // These should all be datum._id
	anchorNames: ["Born", "Give Birth"],
	anchors: [
		"Born": {
			"Father": "Male",
			"Mother": "Female",
			"Birth Place": "Location",
			"Birth Time": "Time"
		},
		"Give Birth": {
			
	]
	anchors: [
		"Person": [{"Born": "Child"}],
		"Male": [{"Give Birth": "Father"}],
		"Female": [{"Give Birth": "Mother"}],
		"Location": ["Birth Place"],
		"Time": ["Birth Time"]
	],
	a:	[
		{"Born": "Child"},
		{"Give Birth", "]
	
		"Child": "target",
		"Father": "Person"
	names: ["Born", "Give Birth"],
	anchorTypes: {
		"Child": "Person",
		"Father": "Person",
		"Mother": "Person",
		"Birth Place" : "Location",
		"Birth Time": "Time"
	},
}

{
	"Child": ""

````

* `Harry Potter` - is a -> `fantasy novel`
*  `Harry Potter` - written by -> `J. K. Rowling`
*  `J. K. Rowling` - author of -> `Harry Potter`
*  


LeftToRightNames: ["written by"]
RightToLeftNames: ["author", "write"]
:published on `