
# OptionListDetail


## Properties

Name | Type
------------ | -------------
`active` | boolean
`created_at` | Date
`description` | string
`id` | string
`key` | string
`name` | string
`updated_at` | Date
`items` | [Array&lt;OptionListItem&gt;](OptionListItem.md)

## Example

```typescript
import type { OptionListDetail } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "active": null,
  "created_at": null,
  "description": null,
  "id": null,
  "key": null,
  "name": null,
  "updated_at": null,
  "items": null,
} satisfies OptionListDetail

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as OptionListDetail
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


