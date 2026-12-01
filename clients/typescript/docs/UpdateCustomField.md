
# UpdateCustomField


## Properties

Name | Type
------------ | -------------
`active` | boolean
`default_value` | any
`field_type` | string
`help_text` | string
`name` | string
`option_list_id` | string
`options` | any
`required` | boolean
`show_in_filters` | boolean
`show_in_list` | boolean
`sort_order` | number

## Example

```typescript
import type { UpdateCustomField } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "active": null,
  "default_value": null,
  "field_type": null,
  "help_text": null,
  "name": null,
  "option_list_id": null,
  "options": null,
  "required": null,
  "show_in_filters": null,
  "show_in_list": null,
  "sort_order": null,
} satisfies UpdateCustomField

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as UpdateCustomField
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


