
# PassFailTrends


## Properties

Name | Type
------------ | -------------
`granularity` | string
`points` | [Array&lt;TrendPoint&gt;](TrendPoint.md)
`project_id` | string

## Example

```typescript
import type { PassFailTrends } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "granularity": null,
  "points": null,
  "project_id": null,
} satisfies PassFailTrends

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as PassFailTrends
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


