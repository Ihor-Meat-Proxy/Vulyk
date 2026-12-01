
# CreateOptionListItem


## Properties

Name | Type
------------ | -------------
`active` | boolean
`colour` | string
`deprecated` | boolean
`description` | string
`key` | string
`label` | string
`sort_order` | number
`value` | string

## Example

```typescript
import type { CreateOptionListItem } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "active": null,
  "colour": null,
  "deprecated": null,
  "description": null,
  "key": null,
  "label": null,
  "sort_order": null,
  "value": null,
} satisfies CreateOptionListItem

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as CreateOptionListItem
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


