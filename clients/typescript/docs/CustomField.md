
# CustomField

Project-resolved field (effective required/default after overrides).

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
`options` | any
`project_id` | string
`required` | boolean
`scope` | string
`show_in_filters` | boolean
`show_in_list` | boolean
`sort_order` | number

## Example

```typescript
import type { CustomField } from '@vulyk/client'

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
  "options": null,
  "project_id": null,
  "required": null,
  "scope": null,
  "show_in_filters": null,
  "show_in_list": null,
  "sort_order": null,
} satisfies CustomField

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as CustomField
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


