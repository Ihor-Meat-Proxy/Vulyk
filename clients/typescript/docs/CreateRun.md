
# CreateRun


## Properties

Name | Type
------------ | -------------
`case_ids` | Array&lt;string&gt;
`case_statuses` | Array&lt;string&gt;
`configuration_ids` | Array&lt;string&gt;
`description` | string
`external_ref` | string
`include_all_cases` | boolean
`meta` | object
`milestone_id` | string
`name` | string
`plan_id` | string
`source` | string
`start` | boolean
`status` | string
`suite_ids` | Array&lt;string&gt;
`tag_names` | Array&lt;string&gt;

## Example

```typescript
import type { CreateRun } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "case_ids": null,
  "case_statuses": null,
  "configuration_ids": null,
  "description": null,
  "external_ref": null,
  "include_all_cases": null,
  "meta": null,
  "milestone_id": null,
  "name": null,
  "plan_id": null,
  "source": null,
  "start": null,
  "status": null,
  "suite_ids": null,
  "tag_names": null,
} satisfies CreateRun

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as CreateRun
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


