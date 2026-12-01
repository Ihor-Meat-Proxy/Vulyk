# RestoreRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**archive** | [**ContentArchive**](ContentArchive.md) | Inline archive (JSON ContentArchive). For ZIP uploads use multipart endpoint. | [optional] 
**conflict** | **str** | skip | overwrite — used with merge | [optional] 
**dry_run** | **bool** |  | [optional] 
**mode** | **str** | new_project | merge | replace | [optional] 
**new_project_key** | **str** | Optional new key when mode&#x3D;new_project and key would clash. | [optional] 
**run_id** | **UUID** | When set, load archive bytes from this completed backup run. | [optional] 
**target_project_id** | **UUID** | Target project for merge/replace. Ignored for new_project (uses archive key, may rename). | [optional] 

## Example

```python
from vulyk_client.models.restore_request import RestoreRequest

# TODO update the JSON string below
json = "{}"
# create an instance of RestoreRequest from a JSON string
restore_request_instance = RestoreRequest.from_json(json)
# print the JSON string representation of the object
print(RestoreRequest.to_json())

# convert the object into a dict
restore_request_dict = restore_request_instance.to_dict()
# create an instance of RestoreRequest from a dict
restore_request_from_dict = RestoreRequest.from_dict(restore_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


