
# AutomatedSuitesQuery


## Properties

Name | Type
------------ | -------------
`created_by` | string
`limit` | number
`offset` | number
`q` | string
`sort` | string
`status` | string

## Example

```typescript
import type { AutomatedSuitesQuery } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "created_by": null,
  "limit": null,
  "offset": null,
  "q": null,
  "sort": null,
  "status": null,
} satisfies AutomatedSuitesQuery

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as AutomatedSuitesQuery
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


