
# OptionListItem


## Properties

Name | Type
------------ | -------------
`active` | boolean
`colour` | string
`created_at` | Date
`deprecated` | boolean
`description` | string
`id` | string
`key` | string
`label` | string
`list_id` | string
`sort_order` | number
`updated_at` | Date
`value` | string

## Example

```typescript
import type { OptionListItem } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "active": null,
  "colour": null,
  "created_at": null,
  "deprecated": null,
  "description": null,
  "id": null,
  "key": null,
  "label": null,
  "list_id": null,
  "sort_order": null,
  "updated_at": null,
  "value": null,
} satisfies OptionListItem

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as OptionListItem
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


