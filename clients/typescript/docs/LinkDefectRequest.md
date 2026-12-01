
# LinkDefectRequest

Record an existing remote issue without calling ALM create (#242).

## Properties

Name | Type
------------ | -------------
`case_id` | string
`external_key` | string
`external_url` | string
`integration_id` | string
`result_id` | string
`status` | string
`title` | string

## Example

```typescript
import type { LinkDefectRequest } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "case_id": null,
  "external_key": null,
  "external_url": null,
  "integration_id": null,
  "result_id": null,
  "status": null,
  "title": null,
} satisfies LinkDefectRequest

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as LinkDefectRequest
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


