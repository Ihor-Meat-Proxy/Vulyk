# CaseListColumnPref


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **str** | Built-in id (&#x60;key&#x60;, &#x60;title&#x60;, …) or &#x60;cf:&lt;uuid&gt;&#x60; for a project custom field. | 
**visible** | **bool** |  | 

## Example

```python
from vulyk_client.models.case_list_column_pref import CaseListColumnPref

# TODO update the JSON string below
json = "{}"
# create an instance of CaseListColumnPref from a JSON string
case_list_column_pref_instance = CaseListColumnPref.from_json(json)
# print the JSON string representation of the object
print(CaseListColumnPref.to_json())

# convert the object into a dict
case_list_column_pref_dict = case_list_column_pref_instance.to_dict()
# create an instance of CaseListColumnPref from a dict
case_list_column_pref_from_dict = CaseListColumnPref.from_dict(case_list_column_pref_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


