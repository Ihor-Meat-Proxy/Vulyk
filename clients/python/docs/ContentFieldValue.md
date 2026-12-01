# ContentFieldValue


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**field_key** | **str** |  | 
**field_name** | **str** |  | 
**value** | **object** |  | 

## Example

```python
from vulyk_client.models.content_field_value import ContentFieldValue

# TODO update the JSON string below
json = "{}"
# create an instance of ContentFieldValue from a JSON string
content_field_value_instance = ContentFieldValue.from_json(json)
# print the JSON string representation of the object
print(ContentFieldValue.to_json())

# convert the object into a dict
content_field_value_dict = content_field_value_instance.to_dict()
# create an instance of ContentFieldValue from a dict
content_field_value_from_dict = ContentFieldValue.from_dict(content_field_value_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


