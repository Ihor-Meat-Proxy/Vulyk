
# CreateCustomField

Legacy create body kept for project-scoped API compatibility.

## Properties

Name | Type
------------ | -------------
`default_value` | any
`entity` | string
`field_type` | string
`help_text` | string
`key` | string
`name` | string
`option_list_id` | string
`options` | any
`required` | boolean
`show_in_filters` | boolean
`show_in_list` | boolean
`sort_order` | number

## Example

```typescript
import type { CreateCustomField } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "default_value": null,
  "entity": null,
  "field_type": null,
  "help_text": null,
  "key": null,
  "name": null,
  "option_list_id": null,
  "options": null,
  "required": null,
  "show_in_filters": null,
  "show_in_list": null,
  "sort_order": null,
} satisfies CreateCustomField

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as CreateCustomField
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


