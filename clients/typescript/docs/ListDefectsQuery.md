
# ListDefectsQuery


## Properties

Name | Type
------------ | -------------
`case_id` | string
`integration_id` | string
`limit` | number
`offset` | number
`q` | string
`result_id` | string
`status` | string

## Example

```typescript
import type { ListDefectsQuery } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "case_id": null,
  "integration_id": null,
  "limit": null,
  "offset": null,
  "q": null,
  "result_id": null,
  "status": null,
} satisfies ListDefectsQuery

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as ListDefectsQuery
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


