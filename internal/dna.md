# Datum Network Architecture
Datum Network Architecture (DNA henceforth) is a content management methodology. It excels at storing highly connected content and view them in different ways.




 that specify how do each data (datum) connects to each other to describe the information in a flexible manner.

Each datum contains information about itself, but nothing more. This includes

Problems to solve

* Scope / Context
* Viewpoint as separate datum or not
* Induce Type
* Sharing and Versioning

What creates uniqueness:

* Name
* Type
* Context

** Only User will know what is unique to them.


# Another Acronym of DNA
Design/Define Note Action: The three meta data of a datum.

requireJS defines uniqueness by the user. User can name the modules however they want. They identify them according to certain mapping (directory structure and config).

namespace is pure hierarchical way to create uniqueness. But It will break down as namespace get bigger and user have to manage more namespace with classes of the same name. It is still confusing to the user and it is troublesome for the user to identify uniquess with the namespace.

I.e.:

* Let the user defined what he is including to his datum.



Example of `Datum`:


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