# ExecutionsTreeNode


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**children** | **List[object]** | Nested campaign/iteration nodes (schema flattened to avoid recursive OpenAPI). | 
**display_id** | **str** | Human-readable id (&#x60;VQA-C-3&#x60; / &#x60;VQA-IT-17&#x60;) when available. | [optional] 
**id** | **UUID** |  | 
**kind** | **str** |  | 
**mode** | **str** |  | [optional] 
**name** | **str** |  | 
**parent_id** | **UUID** |  | [optional] 
**reference** | **str** |  | [optional] 
**status** | **str** |  | [optional] 

## Example

```python
from vulyk_client.models.executions_tree_node import ExecutionsTreeNode

# TODO update the JSON string below
json = "{}"
# create an instance of ExecutionsTreeNode from a JSON string
executions_tree_node_instance = ExecutionsTreeNode.from_json(json)
# print the JSON string representation of the object
print(ExecutionsTreeNode.to_json())

# convert the object into a dict
executions_tree_node_dict = executions_tree_node_instance.to_dict()
# create an instance of ExecutionsTreeNode from a dict
executions_tree_node_from_dict = ExecutionsTreeNode.from_dict(executions_tree_node_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


