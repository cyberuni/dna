# Datum
Each `datum` contains arbitrary amount of information. The information it has should be related to the datum itself, or information that are related to other datums but will not be accessible or seen directly when the user is viewing the other datums. Describe in a different way, any information that should be accissible by two or more datums should be recorded in a `relation datum` that describes such relation and contains such information.

## Type and PreceivedType
Each datum has a type. It is the type that the owner of the datum defines. It's like "one" has the meaning of "one" because someone defines it as "one" and is universally accepted. There could be inheritence and containment (i.e. composition, a Civic is a Honda car is a car is consist of drivetrain and wheels) for the type.

PreceivedType is the preceived type of the subject datum for some consumers. For example, your Honda Civic can be your commute car while it could be an asset to the bank who gives you your car loan.

Structure-wise, type is an attribute to the datum while preceivedType is a `relation` between two datums (or between datum and user/group).

## Uniqueness
In order to make a datum referenceable, there must be a way to define its uniqueness. There are several candidates:

* Internal Ids (_id, collection, database, server names)
* Content Ids (Content and Version): Similar to git/hg. Use the content itself to identify the datum's uniqueness. One benefit using this as uniqueness criteria is that we could have a way to update 'broken link' when the content author make changes (split and merge) datums.

Currently, we will use `_id` as the only criteria for uniqueness. This will definitely change in the future.


Here are some ideas that got rejected:

* Hierarchy-based (Namespace, path, url, etc): Hierarchy is a metadata attached to a datum. It is defined with a specific view point. Datum (and its uniqueness) should not be attached to any specific view point.
* User defined Ids (Name, Type, Context): Rejected because Name is tied to a specific view point (a particular language, at least).


# Relation Datum
Relation datum is a datum that describes the relationship between two or more datums. It exhibits all characteristics of datum

# Example
`Harry Potter` is a `Fantasy Novel`

````
{
	_id: 1,
	name: "Harry Potter",
	type: 3
}


{
	_id: 3,
	name: "Fantasy Novel",
	type: ? // Novel Category
}
````

`Harry Potter and the sorcerer's stone` is a `book`:

````
{
	_id: 2,
	name: "Harry Potter and the sorcerer's stone",
	type: 4
}
{
	_id: 4,
	name: "book"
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

