
# CustomFieldValue


## Properties

Name | Type
------------ | -------------
`field_id` | string
`field_type` | string
`key` | string
`name` | string
`value` | any

## Example

```typescript
import type { CustomFieldValue } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "field_id": null,
  "field_type": null,
  "key": null,
  "name": null,
  "value": null,
} satisfies CustomFieldValue

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as CustomFieldValue
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


