
# TrendPoint


## Properties

Name | Type
------------ | -------------
`bucket` | string
`counts` | [StatusCounts](StatusCounts.md)
`pass_rate` | number
`run_id` | string
`run_name` | string

## Example

```typescript
import type { TrendPoint } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "bucket": null,
  "counts": null,
  "pass_rate": null,
  "run_id": null,
  "run_name": null,
} satisfies TrendPoint

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as TrendPoint
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


