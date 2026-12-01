# CreateTag


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**color** | **str** |  | [optional] 
**name** | **str** |  | 

## Example

```python
from vulyk_client.models.create_tag import CreateTag

# TODO update the JSON string below
json = "{}"
# create an instance of CreateTag from a JSON string
create_tag_instance = CreateTag.from_json(json)
# print the JSON string representation of the object
print(CreateTag.to_json())

# convert the object into a dict
create_tag_dict = create_tag_instance.to_dict()
# create an instance of CreateTag from a dict
create_tag_from_dict = CreateTag.from_dict(create_tag_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


