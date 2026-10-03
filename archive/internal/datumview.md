#DatumView

`DatumView` describes a particular view of the `datum`. Which view is available to the datum depends on its `type` and `preceivedType`.

`Datum` should render any supported view with an empty `DatumView`. `DatumView` contains additional information about the view so that a customized and useful view can be created and stored.

`type` or `preceivedType` can contain a default `datumView` so that a more customized view can be used as default for a particular type. In order to achieve this, the `datumView` should identify related `datum` to be rendered using a query/selector mechanism (because a type is generic and can have multiple instances).

