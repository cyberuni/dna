# Datum

## Uniqueness
* Content Id: SHA of the name + content like in git/hg
  * ...
* (rejected) Hierarchy-based (Namespace, path, url, etc): Hierarchy is a metadata attached to a datum. It is defined with a specific view point. Datum (and its uniqueness) should not be attached to any specific view point.

## Spliting and Merging
When user first create a datum, it typically could be multiple datums mixed together. When user revisit and organize the datum, the user will split or merge (rarely happens) datums. 



1. `System Uniqueness`: Each `datum` must be unique to the system
2. `Semantic Uniqueness`: Each `datum` must be unique to the author and the consumers who reference to it.

`System Uniqueness` can be achieve in several ways:

* Internal Id: _id + collection + database, where all three combined creates a global unique id, similar to DBRefs in mongodb

Uniqueness can only be achieved when both `System Uniqueness` and `Semantic Uniqueness` are satisfied. This is because by design `dna` allows user to create *coarsely* defined datums and refines them along the way. For example, you can create a `travel` datum and use it as a tag/catalog/collection for travel itinerary, booking hotels, travel research etc. Later on you find out there are too many information under `travel` and want to re-organize them into better structure. 
 This is the natural way human brain works and also how creative works are typically done. For example, when writing a novel, the writer can create a datum called **story plots** and add any ideas occurs to him into this datum. Later on, he can refine this **story plots** to multiple datums so that he can better organize them. 

 This is fundamentally different than other systems. `True Uniqueness` is needed because `dna` specifically provide user the capability to define any `datum` he/she wants, includes *splitting* and *merging* of `datum`.


System Uniqueness is they typical uniqueness of an entity. But using typical `_id` as the identifier might not be sufficient. The problem lies in when the user
 
there must be a way to define its uniqueness. There are several candidates:

* Internal Ids (_id, collection, database, server names)
* Content Ids (Content and Version): Similar to git/hg. Use the content itself to identify the datum's uniqueness. One benefit using this as uniqueness criteria is that we could have a way to update 'broken link' when the content author make changes (split and merge) datums.

Currently, we will use `_id` as the only criteria for uniqueness. This will definitely change in the future.


Here are some ideas that got rejected:

* User defined Ids (Name, Type, Context): Rejected because Name is tied to a specific view point (a particular language, at least).

~~~~~~~~~~~~~~~~~~~~~~~~
