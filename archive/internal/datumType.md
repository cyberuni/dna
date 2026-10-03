# Datum Type
Any `datum` can also act as a `type`. A `type` defines the *is a* relation of the `datum`. For example `Chrome` is a `browser` or `chrome` is a `color`.

** TBD, need to explore more regarding single/multi inheritance **
## Single Inheritance Argument
* Each `datum` can have only one `type` -> single heirarchrary.
* Each `datum` can have any number of `preceivedType` that carry special meanings to a certain group of user/audience.

## Multi-inheritance argument
* Each `datum` can have zero or more `type`
* The `type` heirarchrary might not be well defined or fits what the user/audience need and they can add additional `type` to its own `type` to override the behavior.
* Each `datum` can have any number of `preceivedType` that carry special meanings to a certain group of user/audience.

** TODO: Need to have a very concrete definition to differenciate `type` and `preceivedType` **


## View
Each `type` can support one or more `view`. `View` is defined as a string like namespace, for example: `note.markdown.github`. This `view` is used to determine which `application` or `module` can/should be used to render the `datum` of that particular `type`.
