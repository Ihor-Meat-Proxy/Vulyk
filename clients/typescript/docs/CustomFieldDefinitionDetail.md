
# CustomFieldDefinitionDetail


## Properties

Name | Type
------------ | -------------
`active` | boolean
`created_at` | Date
`default_value` | any
`entity` | string
`field_type` | string
`help_text` | string
`id` | string
`key` | string
`name` | string
`option_list_id` | string
`required` | boolean
`scope` | string
`show_in_filters` | boolean
`show_in_list` | boolean
`sort_order` | number
`updated_at` | Date
`in_use` | boolean
`project_ids` | Array&lt;string&gt;
`project_overrides` | [Array&lt;CustomFieldProjectOverride&gt;](CustomFieldProjectOverride.md)

## Example

```typescript
import type { CustomFieldDefinitionDetail } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "active": null,
  "created_at": null,
  "default_value": null,
  "entity": null,
  "field_type": null,
  "help_text": null,
  "id": null,
  "key": null,
  "name": null,
  "option_list_id": null,
  "required": null,
  "scope": null,
  "show_in_filters": null,
  "show_in_list": null,
  "sort_order": null,
  "updated_at": null,
  "in_use": null,
  "project_ids": null,
  "project_overrides": null,
} satisfies CustomFieldDefinitionDetail

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as CustomFieldDefinitionDetail
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


