# PasswordPolicyPublic


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**min_length** | **int** |  | 
**require_digit** | **bool** |  | 
**require_letter** | **bool** |  | 

## Example

```python
from vulyk_client.models.password_policy_public import PasswordPolicyPublic

# TODO update the JSON string below
json = "{}"
# create an instance of PasswordPolicyPublic from a JSON string
password_policy_public_instance = PasswordPolicyPublic.from_json(json)
# print the JSON string representation of the object
print(PasswordPolicyPublic.to_json())

# convert the object into a dict
password_policy_public_dict = password_policy_public_instance.to_dict()
# create an instance of PasswordPolicyPublic from a dict
password_policy_public_from_dict = PasswordPolicyPublic.from_dict(password_policy_public_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


