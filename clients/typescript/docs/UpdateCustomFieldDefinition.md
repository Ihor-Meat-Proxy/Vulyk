
# UpdateCustomFieldDefinition


## Properties

Name | Type
------------ | -------------
`acknowledge_hide_values` | boolean
`active` | boolean
`default_value` | any
`entity` | string
`field_type` | string
`help_text` | string
`key` | string
`name` | string
`option_list_id` | string
`project_ids` | Array&lt;string&gt;
`required` | boolean
`scope` | string
`show_in_filters` | boolean
`show_in_list` | boolean
`sort_order` | number

## Example

```typescript
import type { UpdateCustomFieldDefinition } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "acknowledge_hide_values": null,
  "active": null,
  "default_value": null,
  "entity": null,
  "field_type": null,
  "help_text": null,
  "key": null,
  "name": null,
  "option_list_id": null,
  "project_ids": null,
  "required": null,
  "scope": null,
  "show_in_filters": null,
  "show_in_list": null,
  "sort_order": null,
} satisfies UpdateCustomFieldDefinition

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as UpdateCustomFieldDefinition
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


